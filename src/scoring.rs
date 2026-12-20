//! Scoring based on correctness and speed.

pub const BASE_POINTS: i64 = 100;
pub const MAX_SPEED_BONUS: i64 = 100;
pub const SPEED_LIMIT_SECONDS: f64 = 5.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnswerResult {
    pub correct: bool,
    pub elapsed: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Summary {
    pub score: i64,
    pub max_score: i64,
    pub correct: i64,
    pub total: i64,
    /// Correct answers only.
    pub average_time: f64,
}

impl Summary {
    pub fn rating(&self) -> &'static str {
        if self.max_score == 0 {
            return "";
        }
        let ratio = self.score as f64 / self.max_score as f64;
        if ratio >= 0.8 {
            "Eccellente!"
        } else if ratio >= 0.6 {
            "Molto bene!"
        } else if ratio >= 0.4 {
            "Buono, continua così"
        } else {
            "Serve un po' di pratica"
        }
    }
}

/// Python's `round` uses banker's rounding; mirror it so scores stay identical.
fn round_half_even(x: f64) -> i64 {
    let r = x.round();
    if (x - x.trunc()).abs() == 0.5 && r % 2.0 != 0.0 {
        (r - x.signum()) as i64
    } else {
        r as i64
    }
}

pub fn score_answer(correct: bool, elapsed: f64) -> i64 {
    if !correct {
        return 0;
    }
    let speed_factor = (1.0 - elapsed.max(0.0) / SPEED_LIMIT_SECONDS).max(0.0);
    BASE_POINTS + round_half_even(MAX_SPEED_BONUS as f64 * speed_factor)
}

/// Game summary. The average time counts only correct answers (0.0 if there are none).
pub fn summarize(results: &[AnswerResult]) -> Summary {
    let total = results.len() as i64;
    let correct_times: Vec<f64> = results.iter().filter(|r| r.correct).map(|r| r.elapsed).collect();
    Summary {
        score: results.iter().map(|r| score_answer(r.correct, r.elapsed)).sum(),
        max_score: total * (BASE_POINTS + MAX_SPEED_BONUS),
        correct: correct_times.len() as i64,
        total,
        average_time: if correct_times.is_empty() {
            0.0
        } else {
            correct_times.iter().sum::<f64>() / correct_times.len() as f64
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn score_answer_bounds() {
        assert_eq!(score_answer(true, 0.0), 200);
        assert_eq!(score_answer(true, 5.0), 100);
        assert_eq!(score_answer(true, 60.0), 100);
        assert_eq!(score_answer(false, 0.0), 0);
        assert_eq!(score_answer(true, 2.5), 150);
    }

    #[test]
    fn average_counts_correct_only() {
        let results = [
            AnswerResult { correct: true, elapsed: 1.0 },
            AnswerResult { correct: false, elapsed: 9.0 },
            AnswerResult { correct: true, elapsed: 3.0 },
        ];
        let s = summarize(&results);
        assert_eq!((s.correct, s.total), (2, 3));
        assert_eq!(s.average_time, 2.0);
        assert_eq!(s.max_score, 600);
    }

    #[test]
    fn no_correct_answers_gives_zero_average() {
        let s = summarize(&[AnswerResult { correct: false, elapsed: 1.0 }]);
        assert_eq!(s.average_time, 0.0);
        assert_eq!(s.rating(), "Serve un po' di pratica");
        assert_eq!(summarize(&[]).rating(), "");
    }
}
