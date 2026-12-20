# Note Quiz

Gioco per Mac per imparare a leggere le note. Compare una nota a caso sul
pentagramma, in chiave di sol o di fa (stessa probabilità): premi il bottone
giusto (Do Re Mi Fa Sol La Si) il prima possibile. Dopo 20 note ricevi il
punteggio.

Si può rispondere anche da tastiera: tasti 1-7 oppure C D E F G A B.

## Punteggio

- Nota giusta: 100 punti + un bonus di velocità fino a 100 punti
  (pieno se rispondi subito, zero dopo 5 secondi).
- Nota sbagliata: 0 punti.
- Massimo: 4000 punti.

## Comandi

```bash
uv sync                     # installa le dipendenze
uv run note-quiz            # avvia il gioco
uv run mypy                 # controllo statico dei tipi (strict)
uv run pytest               # test
uv run pyinstaller --windowed --noconfirm --name "Note Quiz" src/note_quiz/__main__.py
open "dist/Note Quiz.app"   # avvia l'app compilata
```
