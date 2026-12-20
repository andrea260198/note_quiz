# Note Quiz

A Mac game for learning to read music. A random note appears on the staff, in
treble or bass clef (equally likely): press the right button (Do Re Mi Fa Sol
La Si) as fast as you can. After 20 notes you get your score.

<p align="center">
  <img src="docs/images/question.png" alt="A note on the treble clef staff, with the seven note buttons below" width="600">
</p>

You can also answer from the keyboard: keys 1-7, or C D E F G A B.

The game's interface is in Italian and uses fixed-do note names
(Do = C, Re = D, Mi = E, Fa = F, Sol = G, La = A, Si = B).

## Feedback

After each answer the note turns green or red. On a wrong answer, the button
you pressed turns red and the correct one turns green, so you learn the note
straight away.

<p align="center">
  <img src="docs/images/wrong-answer.png" alt="A wrong answer in bass clef: the pressed button is red, the correct one green" width="600">
</p>

## Scoring

- Correct note: 100 points plus a speed bonus of up to 100 points
  (full bonus if you answer instantly, none after 5 seconds).
- Wrong note: 0 points.
- Maximum: 4000 points.
- The average time shown counts only correct answers.

## Results and leaderboard

Every game is saved to
`~/Library/Application Support/Note Quiz/results.json`. At the end of the
quiz you see the leaderboard of your 10 best games (on equal scores, the lower
average time wins), with the game you just played highlighted and its position
among all the games you have played.

<p align="center">
  <img src="docs/images/results.png" alt="Results screen with the score, a new record and the leaderboard" width="600">
</p>

If the results file is damaged, it is not overwritten: it is moved aside as
`results.danneggiato-<date-time>.json`, a new file is started, and the results
screen tells you.

## Commands

```bash
cargo run --release         # start the game
cargo test                  # tests
cargo clippy --all-targets  # lints
cargo build --release       # binary in target/release/note-quiz
```

The UI is built with [egui](https://github.com/emilk/egui). The clef symbols are
drawn with the system font Apple Symbols (macOS); without it a text label is shown.
