"""Note logic: clefs, staff positions and names."""

from __future__ import annotations

import random
from dataclasses import dataclass
from enum import Enum
from typing import Final

NOTE_NAMES: Final[tuple[str, ...]] = ("Do", "Re", "Mi", "Fa", "Sol", "La", "Si")

# Lowest and highest step (inclusive): 0 = bottom line, 8 = top line.
# -3..11 allows at most one ledger line below and above the staff.
MIN_STEP: Final = -3
MAX_STEP: Final = 11


class Clef(Enum):
    TREBLE = "sol"
    BASS = "fa"

    @property
    def bottom_line_index(self) -> int:
        """Index in NOTE_NAMES of the note on the bottom line (E4 in treble, G2 in bass)."""
        return 2 if self is Clef.TREBLE else 4


@dataclass(frozen=True, slots=True)
class Note:
    clef: Clef
    step: int

    @property
    def name(self) -> str:
        return note_name(self.clef, self.step)


def note_name(clef: Clef, step: int) -> str:
    return NOTE_NAMES[(clef.bottom_line_index + step) % len(NOTE_NAMES)]


def random_note(rng: random.Random, previous: Note | None = None) -> Note:
    """Return a random note, different from `previous`."""
    while True:
        note = Note(
            clef=rng.choice((Clef.TREBLE, Clef.BASS)),
            step=rng.randint(MIN_STEP, MAX_STEP),
        )
        if note != previous:
            return note
