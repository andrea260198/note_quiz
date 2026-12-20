"""Logica delle note: chiavi, posizioni sul pentagramma e nomi."""

from __future__ import annotations

import random
from dataclasses import dataclass
from enum import Enum
from typing import Final

NOTE_NAMES: Final[tuple[str, ...]] = ("Do", "Re", "Mi", "Fa", "Sol", "La", "Si")

# Step più basso e più alto (inclusi): 0 = prima linea, 8 = quinta linea.
# -3..11 consente fino a due tagli addizionali sotto e sopra il pentagramma.
MIN_STEP: Final = -3
MAX_STEP: Final = 11


class Clef(Enum):
    TREBLE = "sol"
    BASS = "fa"

    @property
    def bottom_line_index(self) -> int:
        """Indice in NOTE_NAMES della nota sulla prima linea (Mi4 in sol, Sol2 in fa)."""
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
    """Restituisce una nota casuale, diversa da `previous`."""
    while True:
        note = Note(
            clef=rng.choice((Clef.TREBLE, Clef.BASS)),
            step=rng.randint(MIN_STEP, MAX_STEP),
        )
        if note != previous:
            return note
