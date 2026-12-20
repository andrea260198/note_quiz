"""Saving game results and the leaderboard."""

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
    played_at: str  # ISO 8601, local time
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


@dataclass(frozen=True, slots=True)
class SaveResult:
    records: list[GameRecord]
    # Copy of the previous file, if it was damaged and could not be updated.
    backup: Path | None = None


def _read_entries(path: Path) -> list[object] | None:
    """Raw history entries: [] if the file does not exist, None if it exists but is
    not a valid JSON list. Other read errors are propagated."""
    try:
        raw = path.read_bytes()
    except FileNotFoundError:
        return []
    try:
        data: object = json.loads(raw)
    except ValueError:
        return None
    return data if isinstance(data, list) else None


def _parse_entries(entries: list[object]) -> list[GameRecord]:
    return [record for raw in entries if (record := _parse_record(raw)) is not None]


def load_records(path: Path) -> list[GameRecord]:
    """Read the saved games; a missing or unreadable file counts as an empty history."""
    try:
        entries = _read_entries(path)
    except OSError:
        return []
    return _parse_entries(entries) if entries is not None else []


def _backup_path(path: Path) -> Path:
    stamp = datetime.now().strftime("%Y%m%d-%H%M%S")
    candidate = path.with_name(f"{path.stem}.danneggiato-{stamp}{path.suffix}")
    counter = 1
    while candidate.exists():
        candidate = path.with_name(f"{path.stem}.danneggiato-{stamp}-{counter}{path.suffix}")
        counter += 1
    return candidate


def save_record(path: Path, record: GameRecord) -> SaveResult:
    """Append a game to the history (atomic write) and return all the games.

    Existing entries are written back unchanged, including unrecognized ones.
    If the file exists but cannot be read as a JSON list, it is moved aside instead
    of being overwritten."""
    entries = _read_entries(path)
    backup: Path | None = None
    if entries is None:
        backup = _backup_path(path)
        os.replace(path, backup)
        entries = []
    records = [*_parse_entries(entries), record]
    entries = [*entries, asdict(record)]

    path.parent.mkdir(parents=True, exist_ok=True)
    fd, tmp_name = tempfile.mkstemp(dir=path.parent, prefix=".results-", suffix=".json")
    try:
        with os.fdopen(fd, "w", encoding="utf-8") as tmp:
            json.dump(entries, tmp, ensure_ascii=False, indent=2)
        os.replace(tmp_name, path)
    except BaseException:
        Path(tmp_name).unlink(missing_ok=True)
        raise
    return SaveResult(records, backup)


def ranking(records: Sequence[GameRecord]) -> list[GameRecord]:
    """Leaderboard: highest score first; on a tie, lowest average time, then the oldest game."""
    return sorted(records, key=lambda r: (-r.score, r.average_time, r.played_at))


def rank_of(records: Sequence[GameRecord], record: GameRecord) -> int:
    """Position (from 1) of `record` in the leaderboard."""
    return ranking(records).index(record) + 1
