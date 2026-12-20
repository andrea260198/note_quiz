"""Main window and game logic."""

from __future__ import annotations

import html
import random
import sys
import time
from collections.abc import Sequence
from pathlib import Path
from typing import Final

from PySide6.QtCore import Qt, QTimer
from PySide6.QtGui import QColor, QFont, QKeyEvent
from PySide6.QtWidgets import (
    QAbstractItemView,
    QApplication,
    QGridLayout,
    QHBoxLayout,
    QHeaderView,
    QLabel,
    QMainWindow,
    QPushButton,
    QStackedWidget,
    QTableWidget,
    QTableWidgetItem,
    QVBoxLayout,
    QWidget,
)

from note_quiz.history import (
    GameRecord,
    default_history_path,
    load_records,
    rank_of,
    ranking,
    save_record,
)
from note_quiz.notes import NOTE_NAMES, Note, random_note
from note_quiz.scoring import AnswerResult, score_answer, summarize
from note_quiz.staff_widget import StaffWidget

NOTES_PER_GAME: Final = 20
FEEDBACK_MS: Final = 450
GREEN: Final = "#2e9d4f"
RED: Final = "#d0393b"
RANKING_SIZE: Final = 10
RANKING_COLUMNS: Final = ["Pos.", "Punteggio", "Corrette", "Tempo medio", "Data"]

# Keys: 1-7 or English note names C D E F G A B.
KEY_TO_INDEX: Final[dict[int, int]] = {
    **{int(Qt.Key.Key_1) + i: i for i in range(7)},
    **{
        int(key): i
        for i, key in enumerate(
            (Qt.Key.Key_C, Qt.Key.Key_D, Qt.Key.Key_E, Qt.Key.Key_F,
             Qt.Key.Key_G, Qt.Key.Key_A, Qt.Key.Key_B)
        )
    },
}

BUTTON_STYLE: Final = """
QPushButton {{
    font-size: 20px; font-weight: 600; padding: 14px 0;
    border-radius: 10px; border: 1px solid #b9b9c3;
    background: {bg}; color: {fg};
}}
QPushButton:hover {{ border-color: #6a6af0; }}
"""


def format_average_time(average_time: float, correct: int) -> str:
    """Average time of the correct answers; a dash if there are none."""
    return f"{average_time:.2f} s" if correct > 0 else "-"


def _button_style(bg: str = "#f4f4f8", fg: str = "#1d1d1f") -> str:
    return BUTTON_STYLE.format(bg=bg, fg=fg)


class GamePage(QWidget):
    def __init__(self, window: MainWindow) -> None:
        super().__init__()
        self._window = window

        self.progress_label = QLabel()
        self.score_label = QLabel()
        for label in (self.progress_label, self.score_label):
            label.setStyleSheet("font-size: 16px;")
        header = QHBoxLayout()
        header.addWidget(self.progress_label)
        header.addStretch()
        header.addWidget(self.score_label)

        self.staff = StaffWidget()

        self.feedback_label = QLabel(" ")
        self.feedback_label.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self.feedback_label.setStyleSheet("font-size: 18px; font-weight: 600;")

        grid = QGridLayout()
        grid.setSpacing(8)
        self.buttons: list[QPushButton] = []
        for i, name in enumerate(NOTE_NAMES):
            button = QPushButton(name)
            button.setFocusPolicy(Qt.FocusPolicy.NoFocus)
            button.setToolTip(f"Tasto {i + 1} oppure {'CDEFGAB'[i]}")
            button.setStyleSheet(_button_style())
            button.clicked.connect(lambda _checked=False, idx=i: window.answer(idx))
            grid.addWidget(button, 0, i)
            self.buttons.append(button)

        layout = QVBoxLayout(self)
        layout.setContentsMargins(20, 16, 20, 20)
        layout.addLayout(header)
        layout.addWidget(self.staff, stretch=1)
        layout.addWidget(self.feedback_label)
        layout.addLayout(grid)

    def reset_buttons(self) -> None:
        for button in self.buttons:
            button.setStyleSheet(_button_style())
            button.setEnabled(True)


class ResultsPage(QWidget):
    def __init__(self, window: MainWindow) -> None:
        super().__init__()
        self.title = QLabel()
        self.title.setAlignment(Qt.AlignmentFlag.AlignCenter)
        title_font = QFont()
        title_font.setPointSize(30)
        title_font.setBold(True)
        self.title.setFont(title_font)

        self.details = QLabel()
        self.details.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self.details.setStyleSheet("font-size: 17px;")

        ranking_title = QLabel(f"Classifica (prime {RANKING_SIZE})")
        ranking_title.setStyleSheet("font-size: 16px; font-weight: 600;")

        self.table = QTableWidget(0, len(RANKING_COLUMNS))
        self.table.setHorizontalHeaderLabels(RANKING_COLUMNS)
        self.table.verticalHeader().setVisible(False)
        self.table.setEditTriggers(QAbstractItemView.EditTrigger.NoEditTriggers)
        self.table.setSelectionMode(QAbstractItemView.SelectionMode.NoSelection)
        self.table.setFocusPolicy(Qt.FocusPolicy.NoFocus)
        self.table.horizontalHeader().setSectionResizeMode(QHeaderView.ResizeMode.Stretch)
        self.table.setStyleSheet("font-size: 14px;")

        again = QPushButton("Gioca ancora")
        again.setStyleSheet(_button_style("#6a6af0", "white"))
        again.setFixedWidth(220)
        again.setFocusPolicy(Qt.FocusPolicy.NoFocus)
        again.clicked.connect(window.start_game)

        layout = QVBoxLayout(self)
        layout.setContentsMargins(24, 20, 24, 20)
        layout.addWidget(self.title)
        layout.addWidget(self.details)
        layout.addSpacing(8)
        layout.addWidget(ranking_title)
        layout.addWidget(self.table, stretch=1)
        layout.addSpacing(8)
        layout.addWidget(again, alignment=Qt.AlignmentFlag.AlignCenter)

    def show_ranking(self, records: Sequence[GameRecord], current: GameRecord | None) -> None:
        top = ranking(records)[:RANKING_SIZE]
        self.table.setRowCount(len(top))
        for row, record in enumerate(top):
            when = record.played_at_datetime.strftime("%d/%m/%Y %H:%M")
            values = (
                str(row + 1),
                str(record.score),
                f"{record.correct}/{record.total}",
                format_average_time(record.average_time, record.correct),
                when,
            )
            is_current = record is current
            for col, value in enumerate(values):
                item = QTableWidgetItem(value)
                item.setTextAlignment(Qt.AlignmentFlag.AlignCenter)
                if is_current:
                    item.setBackground(QColor(GREEN))
                    item.setForeground(QColor("white"))
                    font = item.font()
                    font.setBold(True)
                    item.setFont(font)
                self.table.setItem(row, col, item)


class MainWindow(QMainWindow):
    def __init__(
        self, rng: random.Random | None = None, history_path: Path | None = None
    ) -> None:
        super().__init__()
        self.setWindowTitle("Note Quiz")
        self.resize(760, 600)

        self._history_path = history_path if history_path is not None else default_history_path()

        self._rng = rng if rng is not None else random.Random()
        self._results: list[AnswerResult] = []
        self._note: Note | None = None
        self._shown_at = 0.0
        self._accepting = False

        self._game = GamePage(self)
        self._end = ResultsPage(self)
        self._stack = QStackedWidget()
        self._stack.addWidget(self._game)
        self._stack.addWidget(self._end)
        self.setCentralWidget(self._stack)

        self.start_game()

    # --- game flow -------------------------------------------------------

    def start_game(self) -> None:
        self._results = []
        self._note = None
        self._stack.setCurrentWidget(self._game)
        self._next_note()

    def _next_note(self) -> None:
        if len(self._results) >= NOTES_PER_GAME:
            self._show_results()
            return
        self._note = random_note(self._rng, self._note)
        self._game.reset_buttons()
        self._game.staff.set_note(self._note)
        self._game.feedback_label.setText(" ")
        self._update_header()
        self._accepting = True
        self._shown_at = time.perf_counter()

    def answer(self, index: int) -> None:
        if not self._accepting or self._note is None:
            return
        elapsed = time.perf_counter() - self._shown_at
        self._accepting = False

        correct_index = NOTE_NAMES.index(self._note.name)
        correct = index == correct_index
        self._results.append(AnswerResult(correct=correct, elapsed=elapsed))

        buttons = self._game.buttons
        buttons[correct_index].setStyleSheet(_button_style(GREEN, "white"))
        if correct:
            points = score_answer(correct, elapsed)
            self._game.feedback_label.setStyleSheet(f"font-size: 18px; font-weight: 600; color: {GREEN};")
            self._game.feedback_label.setText(f"Giusto! +{points}  ({elapsed:.2f} s)")
            self._game.staff.set_note(self._note, QColor(GREEN))
        else:
            buttons[index].setStyleSheet(_button_style(RED, "white"))
            self._game.feedback_label.setStyleSheet(f"font-size: 18px; font-weight: 600; color: {RED};")
            self._game.feedback_label.setText(f"No, era {self._note.name}")
            self._game.staff.set_note(self._note, QColor(RED))
        self._update_header()
        QTimer.singleShot(FEEDBACK_MS if correct else FEEDBACK_MS * 2, self._next_note)

    def _update_header(self) -> None:
        current = min(len(self._results) + 1, NOTES_PER_GAME) if self._accepting else len(self._results)
        self._game.progress_label.setText(f"Nota {max(current, 1)}/{NOTES_PER_GAME}")
        score = summarize(self._results).score
        self._game.score_label.setText(f"Punteggio: {score}")

    def _show_results(self) -> None:
        summary = summarize(self._results)
        record = GameRecord.from_summary(summary)
        lines = [
            summary.rating,
            f"Note corrette: <b>{summary.correct}/{summary.total}</b>"
            f" &nbsp; Tempo medio (risposte corrette): <b>{format_average_time(summary.average_time, summary.correct)}</b>",
        ]
        try:
            saved = save_record(self._history_path, record)
            records = saved.records
            if saved.backup is not None:
                lines.append(
                    f"<span style='color:{RED}'>Il file dei risultati era danneggiato:"
                    f" copia salvata come {html.escape(saved.backup.name)}</span>"
                )
        except OSError as exc:
            records = [*load_records(self._history_path), record]
            lines.append(f"<span style='color:{RED}'>Impossibile salvare il risultato: {exc.strerror}</span>")
        position = rank_of(records, record)
        if position == 1 and len(records) > 1:
            lines.append(f"<b style='color:{GREEN}'>Nuovo record!</b>")
        games = "1 partita" if len(records) == 1 else f"{len(records)} partite"
        lines.append(f"Posizione in classifica: <b>{position}</b> su {games}")

        self._end.title.setText(f"{summary.score} / {summary.max_score}")
        self._end.details.setText("<br>".join(lines))
        self._end.show_ranking(records, record)
        self._stack.setCurrentWidget(self._end)

    # --- keyboard --------------------------------------------------------

    def keyPressEvent(self, event: QKeyEvent) -> None:  # noqa: N802 (Qt API)
        # Ignore auto-repeat from a held key: otherwise it would also answer
        # the next note.
        index = KEY_TO_INDEX.get(event.key())
        if index is not None and self._stack.currentWidget() is self._game:
            if not event.isAutoRepeat():
                self.answer(index)
        elif event.key() in (Qt.Key.Key_Return, Qt.Key.Key_Enter, Qt.Key.Key_Space) and (
            self._stack.currentWidget() is self._end
        ):
            if not event.isAutoRepeat():
                self.start_game()
        else:
            super().keyPressEvent(event)


def main() -> None:
    app = QApplication(sys.argv)
    app.setApplicationName("Note Quiz")
    window = MainWindow()
    window.show()
    sys.exit(app.exec())
