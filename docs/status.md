---
summary: What is being worked on, what comes next, which faults are known and which questions are open. Read it at the start of a session.
updated: 2027-01-02
---

# Status

## Now

Nothing is being worked on. Version 1.1.0 is published (2 January 2027).

## Next

Only what real use shows. Candidates: a second OCR engine, history, saving the picture ([product.md](product.md#later-and-never)).

## Blocked

Nothing.

## Known faults

- At text sizes above 100 % the ground of a longer translation can reach over the edge of a narrow coloured column.
- A title only a little larger than the text right under it is joined to it.
- After a failed change of language the panel keeps its height, so the message pushes the original under the edge and it scrolls.
- If Windows starts the program while the settings file is held, and the file is then broken or deleted, *A+* or *Keep open* in the panel saves the defaults, and the next text goes to MyMemory.
- `npm audit` names `tinypool` under `vitest` 3, which only runs our tests. The repaired one needs `vitest` 5. `cargo audit` names `zip` under the updater, which opens no zip for us, and parts for Linux.
- All three windows share one list of commands. Tauri can give each window only the ones it uses (`AppManifest::commands` in `build.rs`).

## Open questions

- Is a code-signing certificate ever bought (TD-03)? It costs money every year.
- The overlay needs about 0.5 s instead of 0.25 s (NFR-P1, TD-04). Faster only with a browser engine kept in memory. Does anybody feel it?
- Does enlarging and contrast help on real screens (TD-11)?
