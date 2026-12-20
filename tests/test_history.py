from datetime import datetime
from pathlib import Path

from note_quiz.history import GameRecord, load_records, rank_of, ranking, save_record
from note_quiz.scoring import Summary


def _record(score: int, average_time: float = 1.0, day: int = 1) -> GameRecord:
    summary = Summary(score=score, max_score=4000, correct=20, total=20, average_time=average_time)
    return GameRecord.from_summary(summary, datetime(2026, 12, day, 10, 0, 0))


def test_missing_or_corrupt_file_is_empty(tmp_path: Path) -> None:
    path = tmp_path / "results.json"
    assert load_records(path) == []
    path.write_text("non e' json", encoding="utf-8")
    assert load_records(path) == []
    path.write_text('[{"score": "x"}, 3]', encoding="utf-8")
    assert load_records(path) == []


def test_save_and_reload(tmp_path: Path) -> None:
    path = tmp_path / "sub" / "results.json"
    first = _record(1000, day=1)
    second = _record(3000, day=2)
    save_record(path, first)
    all_records = save_record(path, second)
    assert all_records == [first, second]
    assert load_records(path) == [first, second]


def test_ranking_order() -> None:
    slow = _record(2000, average_time=2.0, day=1)
    fast = _record(2000, average_time=1.0, day=2)
    best = _record(3500, day=3)
    worst = _record(500, day=4)
    records = [slow, fast, best, worst]
    assert ranking(records) == [best, fast, slow, worst]
    assert rank_of(records, slow) == 3
