//! Note logic: clefs, staff positions and names.

use rand::Rng;

pub const NOTE_NAMES: [&str; 7] = ["Do", "Re", "Mi", "Fa", "Sol", "La", "Si"];

/// Lowest and highest step (inclusive): 0 = bottom line, 8 = top line.
/// -3..=11 allows at most one ledger line below and above the staff.
pub const MIN_STEP: i32 = -3;
pub const MAX_STEP: i32 = 11;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Clef {
    Treble,
    Bass,
}

impl Clef {
    /// Index in `NOTE_NAMES` of the note on the bottom line (E4 in treble, G2 in bass).
    pub fn bottom_line_index(self) -> i32 {
        match self {
            Clef::Treble => 2,
            Clef::Bass => 4,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Note {
    pub clef: Clef,
    pub step: i32,
}

impl Note {
    pub fn name_index(self) -> usize {
        note_index(self.clef, self.step)
    }

    pub fn name(self) -> &'static str {
        NOTE_NAMES[self.name_index()]
    }
}

pub fn note_index(clef: Clef, step: i32) -> usize {
    (clef.bottom_line_index() + step).rem_euclid(NOTE_NAMES.len() as i32) as usize
}

/// Return a random note, different from `previous`.
pub fn random_note<R: Rng>(rng: &mut R, previous: Option<Note>) -> Note {
    loop {
        let note = Note {
            clef: if rng.random_bool(0.5) { Clef::Treble } else { Clef::Bass },
            step: rng.random_range(MIN_STEP..=MAX_STEP),
        };
        if Some(note) != previous {
            return note;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{SeedableRng, rngs::StdRng};

    #[test]
    fn names_follow_clef() {
        assert_eq!(note_index(Clef::Treble, 0), 2); // E4 = Mi
        assert_eq!(Note { clef: Clef::Treble, step: -2 }.name(), "Do");
        assert_eq!(Note { clef: Clef::Bass, step: 0 }.name(), "Sol");
        assert_eq!(Note { clef: Clef::Bass, step: -3 }.name(), "Re");
    }

    #[test]
    fn random_notes_are_in_range_and_never_repeat() {
        let mut rng = StdRng::seed_from_u64(0);
        let mut previous = None;
        for _ in 0..500 {
            let note = random_note(&mut rng, previous);
            assert!((MIN_STEP..=MAX_STEP).contains(&note.step));
            assert_ne!(Some(note), previous);
            previous = Some(note);
        }
    }
}
