import random

from note_quiz.notes import MAX_STEP, MIN_STEP, Clef, Note, note_name, random_note


def test_treble_clef_names() -> None:
    assert note_name(Clef.TREBLE, 0) == "Mi"  # prima linea
    assert note_name(Clef.TREBLE, 2) == "Sol"  # seconda linea
    assert note_name(Clef.TREBLE, 8) == "Fa"  # quinta linea
    assert note_name(Clef.TREBLE, -2) == "Do"  # Do centrale, primo taglio sotto


def test_bass_clef_names() -> None:
    assert note_name(Clef.BASS, 0) == "Sol"
    assert note_name(Clef.BASS, 6) == "Fa"  # quarta linea
    assert note_name(Clef.BASS, 8) == "La"
    assert note_name(Clef.BASS, 10) == "Do"  # Do centrale, primo taglio sopra


def test_random_note_in_range_and_not_repeated() -> None:
    rng = random.Random(42)
    previous: Note | None = None
    clefs: set[Clef] = set()
    for _ in range(500):
        note = random_note(rng, previous)
        assert MIN_STEP <= note.step <= MAX_STEP
        assert note != previous
        clefs.add(note.clef)
        previous = note
    assert clefs == {Clef.TREBLE, Clef.BASS}
