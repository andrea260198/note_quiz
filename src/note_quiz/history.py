"""Salvataggio dei risultati delle partite e classifica."""

from __future__ import annotations

import json
import os
import tempfile
from collections.abc import Sequence
from dataclasses import asdict, dataclass
from datetime import datetime
from pathlib import Path
from typing import Final

from note_quiz.scoring import Summary

APP_DIR_NAME: Final = "Note Quiz"
HISTORY_FILE_NAME: Final = "results.json"


@dataclass(frozen=True, slots=True)
class GameRecord:
    played_at: str  # ISO 8601, ora locale
    score: int
    max_score: int
    correct: int
    total: int
    average_time: float

    @classmethod
    def from_summary(cls, summary: Summary, played_at: datetime | None = None) -> GameRecord:
        when = played_at if played_at is not None else datetime.now()
        return cls(
            played_at=when.isoformat(timespec="seconds"),
            score=summary.score,
            max_score=summary.max_score,
            correct=summary.correct,
            total=summary.total,
            average_time=summary.average_time,
        )

    @property
    def played_at_datetime(self) -> datetime:
        return datetime.fromisoformat(self.played_at)


def default_history_path() -> Path:
    """~/Library/Application Support/Note Quiz/results.json"""
    return Path.home() / "Library" / "Application Support" / APP_DIR_NAME / HISTORY_FILE_NAME


def _parse_record(raw: object) -> GameRecord | None:
    if not isinstance(raw, dict):
        return None
    try:
        played_at = raw["played_at"]
        score = raw["score"]
        max_score = raw["max_score"]
        correct = raw["correct"]
        total = raw["total"]
        average_time = raw["average_time"]
    except KeyError:
        return None
    if not (
        isinstance(played_at, str)
        and isinstance(score, int)
        and isinstance(max_score, int)
        and isinstance(correct, int)
        and isinstance(total, int)
        and isinstance(average_time, (int, float))
    ):
        return None
    try:
        datetime.fromisoformat(played_at)
    except ValueError:
        return None
    return GameRecord(played_at, score, max_score, correct, total, float(average_time))


def load_records(path: Path) -> list[GameRecord]:
    """Legge le partite salvate; un file assente o illeggibile vale come storico vuoto."""
    try:
        data: object = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return []
    if not isinstance(data, list):
        return []
    return [record for raw in data if (record := _parse_record(raw)) is not None]


def save_record(path: Path, record: GameRecord) -> list[GameRecord]:
    """Aggiunge una partita allo storico (scrittura atomica) e restituisce tutte le partite."""
    records = [*load_records(path), record]
    path.parent.mkdir(parents=True, exist_ok=True)
    fd, tmp_name = tempfile.mkstemp(dir=path.parent, prefix=".results-", suffix=".json")
    try:
        with os.fdopen(fd, "w", encoding="utf-8") as tmp:
            json.dump([asdict(r) for r in records], tmp, ensure_ascii=False, indent=2)
        os.replace(tmp_name, path)
    except BaseException:
        Path(tmp_name).unlink(missing_ok=True)
        raise
    return records


def ranking(records: Sequence[GameRecord]) -> list[GameRecord]:
    """Classifica: punteggio più alto prima; a parità, tempo medio più basso, poi la partita più vecchia."""
    return sorted(records, key=lambda r: (-r.score, r.average_time, r.played_at))


def rank_of(records: Sequence[GameRecord], record: GameRecord) -> int:
    """Posizione (da 1) di `record` nella classifica."""
    return ranking(records).index(record) + 1
