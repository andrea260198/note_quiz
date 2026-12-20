from note_quiz.scoring import AnswerResult, score_answer, summarize


def test_score_answer() -> None:
    assert score_answer(False, 0.5) == 0
    assert score_answer(True, 0.0) == 200
    assert score_answer(True, 2.5) == 150
    assert score_answer(True, 10.0) == 100


def test_summarize() -> None:
    results = [AnswerResult(True, 0.0), AnswerResult(False, 1.0), AnswerResult(True, 5.0)]
    summary = summarize(results)
    assert summary.score == 300
    assert summary.max_score == 600
    assert summary.correct == 2
    assert summary.total == 3
    assert summary.average_time == 2.0


def test_summarize_empty() -> None:
    assert summarize([]).score == 0
