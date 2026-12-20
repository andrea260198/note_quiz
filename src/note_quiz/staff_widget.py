"""Widget that draws the staff with the clef and the current note."""

from __future__ import annotations

from typing import Final

from PySide6.QtCore import QPointF, QRectF, Qt
from PySide6.QtGui import QColor, QFont, QPainter, QPaintEvent, QPen
from PySide6.QtWidgets import QSizePolicy, QWidget

from note_quiz.notes import Clef, Note

CLEF_GLYPHS: Final[dict[Clef, str]] = {Clef.TREBLE: "\U0001d11e", Clef.BASS: "\U0001d122"}
MUSIC_FONT_FAMILY: Final = "Apple Symbols"
# Line spaces visible vertically: 4 for the staff + margin for ledger lines.
VISIBLE_SPACES: Final = 11.0


class StaffWidget(QWidget):
    def __init__(self, parent: QWidget | None = None) -> None:
        super().__init__(parent)
        self._note: Note | None = None
        self._note_color = QColor("black")
        self.setMinimumSize(420, 260)
        self.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Expanding)

    def set_note(self, note: Note | None, color: QColor | None = None) -> None:
        self._note = note
        self._note_color = color if color is not None else QColor("black")
        self.update()

    # --- geometry --------------------------------------------------------

    def _space(self) -> float:
        return min(self.height() / VISIBLE_SPACES, self.width() / 22.0)

    def _y_for_step(self, step: int) -> float:
        """Y coordinate of a step (step 4 = middle line, at the widget's center)."""
        return self.height() / 2 - (step - 4) * self._space() / 2

    # --- drawing ---------------------------------------------------------

    def paintEvent(self, event: QPaintEvent) -> None:  # noqa: N802 (Qt API)
        painter = QPainter(self)
        painter.setRenderHint(QPainter.RenderHint.Antialiasing)
        painter.fillRect(self.rect(), QColor("white"))

        s = self._space()
        staff_width = s * 16
        left = (self.width() - staff_width) / 2
        right = left + staff_width

        line_pen = QPen(QColor("black"), max(1.0, s * 0.08))
        painter.setPen(line_pen)
        for step in range(0, 9, 2):
            y = self._y_for_step(step)
            painter.drawLine(QPointF(left, y), QPointF(right, y))

        if self._note is None:
            painter.end()
            return

        self._draw_clef(painter, self._note.clef, left, s)
        self._draw_note(painter, self._note.step, left + staff_width * 0.62, s, line_pen)
        painter.end()

    def _draw_clef(self, painter: QPainter, clef: Clef, left: float, s: float) -> None:
        font = QFont(MUSIC_FONT_FAMILY)
        painter.setPen(QColor("black"))
        if clef is Clef.TREBLE:
            # The treble clef's curl wraps around the second line (G).
            font.setPixelSize(round(s * 9.0))
            painter.setFont(font)
            baseline = self._y_for_step(2) + s * 1.8
        else:
            # The bass clef's two dots enclose the fourth line (F).
            font.setPixelSize(round(s * 4.6))
            painter.setFont(font)
            baseline = self._y_for_step(6) + s * 2.07
        painter.drawText(QPointF(left + s * 0.4, baseline), CLEF_GLYPHS[clef])

    def _draw_note(
        self, painter: QPainter, step: int, x: float, s: float, line_pen: QPen
    ) -> None:
        y = self._y_for_step(step)
        head_w = s * 1.3
        head_h = s * 0.95

        # Ledger lines (on the even steps outside 0..8).
        painter.setPen(line_pen)
        ledger_half = head_w * 0.95
        ledger_steps = list(range(-2, step - 1, -2)) + list(range(10, step + 1, 2))
        for ledger in ledger_steps:
            ly = self._y_for_step(ledger)
            painter.drawLine(QPointF(x - ledger_half, ly), QPointF(x + ledger_half, ly))

        # Stem: down on the left from the middle line up, otherwise up on the right.
        painter.setPen(QPen(self._note_color, max(1.2, s * 0.11)))
        stem_len = s * 3.5
        if step >= 4:
            sx = x - head_w / 2 + s * 0.06
            painter.drawLine(QPointF(sx, y), QPointF(sx, y + stem_len))
        else:
            sx = x + head_w / 2 - s * 0.06
            painter.drawLine(QPointF(sx, y), QPointF(sx, y - stem_len))

        # Note head, slightly tilted.
        painter.save()
        painter.translate(x, y)
        painter.rotate(-20)
        painter.setPen(Qt.PenStyle.NoPen)
        painter.setBrush(self._note_color)
        painter.drawEllipse(QRectF(-head_w / 2, -head_h / 2, head_w, head_h))
        painter.restore()
