import os
import random
from pathlib import Path

os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")

from PySide6.QtCore import QEvent, Qt  # noqa: E402
from PySide6.QtGui import QKeyEvent  # noqa: E402
from PySide6.QtWidgets import QApplication  # noqa: E402

from note_quiz.app import MainWindow  # noqa: E402

_app = QApplication.instance() or QApplication([])


def _key(key: Qt.Key, auto_repeat: bool) -> QKeyEvent:
    return QKeyEvent(
        QEvent.Type.KeyPress, key, Qt.KeyboardModifier.NoModifier, "", auto_repeat
    )


def test_auto_repeat_does_not_answer(tmp_path: Path) -> None:
    window = MainWindow(rng=random.Random(0), history_path=tmp_path / "results.json")
    window.keyPressEvent(_key(Qt.Key.Key_1, auto_repeat=True))
    assert window._results == []
    window.keyPressEvent(_key(Qt.Key.Key_1, auto_repeat=False))
    assert len(window._results) == 1
