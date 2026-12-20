"""Calcolo del punteggio in base a correttezza e velocità."""

from __future__ import annotations

from collections.abc import Sequence
from dataclasses import dataclass
from typing import Final

BASE_POINTS: Final = 100
MAX_SPEED_BONUS: Final = 100
SPEED_LIMIT_SECONDS: Final = 5.0


@dataclass(frozen=True, slots=True)
class AnswerResult:
    correct: bool
    elapsed: float


@dataclass(frozen=True, slots=True)
class Summary:
    score: int
    max_score: int
    correct: int
    total: int
    average_time: float

    @property
    def rating(self) -> str:
        if self.max_score == 0:
            return ""
        ratio = self.score / self.max_score
        if ratio >= 0.8:
            return "Eccellente!"
        if ratio >= 0.6:
            return "Molto bene!"
        if ratio >= 0.4:
            return "Buono, continua così"
        return "Serve un po' di pratica"


def score_answer(correct: bool, elapsed: float) -> int:
    if not correct:
        return 0
    speed_factor = max(0.0, 1.0 - max(0.0, elapsed) / SPEED_LIMIT_SECONDS)
    return BASE_POINTS + round(MAX_SPEED_BONUS * speed_factor)


def summarize(results: Sequence[AnswerResult]) -> Summary:
    total = len(results)
    return Summary(
        score=sum(score_answer(r.correct, r.elapsed) for r in results),
        max_score=total * (BASE_POINTS + MAX_SPEED_BONUS),
        correct=sum(1 for r in results if r.correct),
        total=total,
        average_time=sum(r.elapsed for r in results) / total if total else 0.0,
    )
