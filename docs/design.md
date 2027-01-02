---
summary: "The look of version 1.1, called Marker: colour tokens with measured contrast, type, sizes, every component with all states, each view, contrast themes, icons, and what is forbidden. Open it before drawing or building anything a person sees."
updated: 2027-01-02
---

# Design: Marker

The look of version 1.1. What stands where and does what: [site.md](site.md).

## 1. Idea

The program is a highlighter for the screen: you mark a text and can read it. Yellow has one meaning everywhere, *marked or chosen*; everything else is ink, paper and one cool grey. The person's own screen is never changed outside the box, and our windows use the places, sizes and font of Windows.

## 2. Tokens

For `src/styles/index.css`, in place of today's `@theme`, `body.otr-surface` colours and `--color-scrim`, `--color-selection`. Change a value here and there, nowhere else. No component holds a colour of its own.

```css
:root {
  color-scheme: light;               /* on the root, or the scroll bar follows Windows and not the theme */
  --page: #ffffff;   --side: #eef1f3;   --ink: #15191e;    --soft: #56606a;
  --line: #dfe4e8;   --edge: #7e8791;   --off: #7e8791;    --danger: #b3261e;  --on-danger: #ffffff;
  --hover: rgb(21 25 30 / 0.07);        --press: rgb(21 25 30 / 0.13);
  --plate: #15191e;  --plate-hover: #2a3138;  --plate-press: #3a434c;  --on-plate: #ffffff;
  --mark: #ffd60a;   --mark-hover: #ffe14d;   --mark-press: #e6bf00;   --on-mark: #15191e;
  --mark-edge: #15191e;  --window-edge: #15191e;
  /* Over foreign pictures, the same in both themes. */
  --over: #15191e;   --over-ink: #f2f4f5;  --over-soft: #a9b2bb;  --over-line: #3a434c;  --over-rim: rgb(255 255 255 / 0.28);
}
:root[data-theme='dark'] {
  color-scheme: dark;
  --page: #1b2026;   --side: #12161a;   --ink: #f2f4f5;    --soft: #a9b2bb;
  --line: #313941;   --edge: #77828d;   --off: #77828d;    --danger: #ff9c94;  --on-danger: #15191e;
  --hover: rgb(242 244 245 / 0.09);     --press: rgb(242 244 245 / 0.16);
  --plate: #f2f4f5;  --plate-hover: #d9dee2;  --plate-press: #c3cad0;  --on-plate: #15191e;
  --mark-edge: #ffd60a;  --window-edge: #8a949e;
}
@theme inline {
  --font-ui: 'Segoe UI Variable Text', 'Segoe UI', sans-serif;
  --font-title: 'Segoe UI Variable Display', 'Segoe UI', sans-serif;
  --text-hint: 12px;   --text-hint--line-height: 16px;
  --text-ui: 14px;     --text-ui--line-height: 20px;
  --text-title: 24px;  --text-title--line-height: 32px;
  --radius-mark: 2px;  --radius-control: 4px;  --radius-window: 6px;
  --color-page: var(--page);  --color-side: var(--side);  --color-ink: var(--ink);  --color-soft: var(--soft);
  --color-line: var(--line);  --color-edge: var(--edge);  --color-off: var(--off);
  --color-danger: var(--danger);  --color-on-danger: var(--on-danger);  --color-hover: var(--hover);  --color-press: var(--press);
  --color-plate: var(--plate);  --color-plate-hover: var(--plate-hover);  --color-plate-press: var(--plate-press);  --color-on-plate: var(--on-plate);
  --color-mark: var(--mark);  --color-mark-hover: var(--mark-hover);  --color-mark-press: var(--mark-press);
  --color-on-mark: var(--on-mark);  --color-mark-edge: var(--mark-edge);  --color-window-edge: var(--window-edge);
  --color-over: var(--over);  --color-over-ink: var(--over-ink);  --color-over-soft: var(--over-soft);  --color-over-line: var(--over-line);
}
```

Calculated contrast. Needed: text 4.5, edges and states 3.

| Token | For | Light: on page / side | Dark: on page / side |
| - | - | - | - |
| `ink` | text, icons | 17.7 / 15.6 | 14.9 / 16.5 |
| `soft` | hints, original text | 6.4 / 5.7 | 7.6 / 8.5 |
| `edge` | edge of controls at rest; pointed at or pressed it becomes `soft` | 3.6 / 3.2 | 4.2 / 4.6 |
| `danger` | fault, remove | 6.5 / 5.8 | 8.1 / 9.0 |
| `on-danger` on `danger` | "Remove the key?" | 6.5 | 8.8 |
| `on-plate` on `plate`, pointed at, pressed | first button, key caps | 17.7, 13.2, 10.1 | 16.0, 13.0, 10.7 |
| `on-mark` on `mark`, pointed at, pressed | everything chosen | 12.5, 13.6, 9.9 | the same |
| `mark` on the page | never alone in light: it needs `mark-edge` (17.7) | **1.4** | 11.6 |
| `off` | not possible (exempt, still readable) | 3.6 | 4.2 |
| `line` | separates only, carries no meaning | 1.3 | 1.4 |
| `over-ink`, `over-soft` on `over` | bar, hint, notes | 16.0, 8.2 | the same |

- `mark` never follows the accent colour of Windows, nor does anything else here. Selected text: `mark` with `on-mark`.
- **Title bar**: the native one, no colour of its own. Theme setting *Light* → window theme light, *Dark* → dark, *System* → none set, so that Windows decides (`WebviewWindow::set_theme`, `Some(Light)`, `Some(Dark)`, `None`). Set when the window is made and at every change of the setting. The window's background colour is `page`, or it flashes white when opening in dark.

## 3. Type

| Use | Size / line | Weight |
| - | - | - |
| Title of a place, `font-title` | 24 / 32 | 700 |
| Name in About | 16 / 22 | 600 |
| Label of a row, chosen thing, first button, key cap | 14 / 20 (key cap 12 / 20) | 600 |
| Text, control, button | 14 / 20 | 400 |
| Hint, small heading, key in the bar | 12 / 16 | 400 |
| Translation in the panel | 18 / 26 × text size | 500 |
| Original in the panel | 14 / 20 × text size | 400, `soft` |
| Sentence to try at first start | 20 / 28 | 400 |
| Translation on the picture | as [fitted](specs/overlay.md), 10 px at least | 500 |

Nothing under 12 px except a translation that has to fit. Windows 10 has no Variable font: "Segoe UI" takes over, 500 becomes 400 and 600 is its Semibold. Widths differ by a few pixels, so no width is made to fit a word exactly. Sentence case, no capitals, no letter spacing.

## 4. Space, lines, corners, heights

- Steps: 4, 8, 12, 16, 20, 24, 32, 48. Nothing between, except 2 inside a mark.
- Settings: side list 168 wide, padding 20 12; place: padding 20 32 0, title, 8 below it. Row at least 60 high, 8 above and below, `line` between rows, none under the last. No cards.
- Controls 32 high, in the panel header and foot 28. Select and field in a row 240 wide, field beside a button 140. Control to control 8, label to control 16.
- Corners: mark 2, control 4, panel and bar 6, Settings as Windows gives them. Lines 1 px, edge of the switch 2, frame 3.
- Shadow: none of our own. The panel has what Windows gives a frameless window, and a 1 px `window-edge`, because it lies over anything.

## 5. Components

All: **focus** `outline: 2px solid var(--ink); outline-offset: 2px`, only for the keyboard (`:focus-visible`), on the overlay in `over-ink` and inside (`-4px`). **Not possible**: text `off`, edge `line`, no pointer change. **Pointed at / pressed**: ground `hover` / `press`, edge `soft`, unless the table says more.

| Component | At rest | Chosen, busy, fault |
| - | - | - |
| Side list | icon 16, gap 10, text with padding 1 7 2; entry 36 high | the **word** is marked: `mark`, 600, 2 px `mark-edge` line under it in light |
| Row | label 600, hint `soft` under it (two lines at most, then "…" with the full text on hover), control right | fault: hint in `danger` says what is wrong |
| Select | ground `page`, edge, arrow 12, a native `<select>` with `appearance: none` | in the panel header it is marked: `mark`, 600, edge `mark-edge`, 28 high. Busy: not possible, keeps the yellow |
| Key field | key caps: `plate`, 12 / 20, padding 0 7, corner 3, gap 5 | recording: focus ring and "Press the new keys" in `soft`. Fault: edge 2 px `danger`, the old keys return |
| Text field | placeholder `soft` | fault: edge 2 px `danger` and the hint. Saved key: "•••••••• saved" |
| Button | `page`, edge | busy: the word changes ("Testing…"), not possible meanwhile |
| First button, one in a window or message | `plate`, 600; pointed at and pressed have their own tokens | busy: as Button. **Never yellow**: it is not chosen, it is offered (the first sheet still shows it yellow) |
| Remove | Button with text `danger` | asks once in its own place: ground `danger`, "Remove the key?", width grows to the left. Second press removes; `Esc` or leaving it returns. No timer |
| Three-part choice | 240 × 32, parts equal, `line` in `edge` between | chosen: `mark`, 600, 2 px `mark-edge` line below in light |
| Switch | 44 × 22, edge 2 px `edge`, knob 14 in `edge`, left | on: ground `mark`, edge `mark-edge`, knob `on-mark`, right |
| Message line | above the places, over the full width, at least 44 high, padding 6 16 6 20, warning icon `danger`, first sentence 600, `line` below | one first button at the right; none if nothing can be done. Good news has the tick in `ink`, no green |
| Copy | quiet button: no edge, icon 16 and word | tick and "Copied" for 1.2 s, in the same width |
| Keep open | quiet button, pin and words | on: marked like the select, `aria-pressed` |
| Result bar | `over`, 40 high, hangs on the lower edge of the frame at the left like a tab: corners 0 0 6 6, 1 px `over-rim` outside. Languages with the target marked, then *Copy* with the key in `over-soft`, then *Show panel*, `over-line` between | "Copied" as above. No room below: on the upper edge, corners 6 6 0 0. No room either: inside the box at the bottom. Too long for the right side: flush with the right edge of the box, always on its screen |
| Hint | `over`, corner 6, 20 above the lower edge of each screen, centred; keys as caps in `over-ink` with `over` letters | moves to the upper edge if the box or its bar would touch it |
| Note on the overlay | form and place of the bar, at most 420 wide, padding 10 14: first line 14 in `over-ink`, second 12 in `over-soft` | with a button: `over-ink` ground, `over` text, 32 high, under the words |

**Selection frame.** From outside: 1 ink (`over`), 3 `mark`, 1 ink, drawn around the box and never over its contents; at the edge of the desktop it moves inwards. The same while drawing, working and with the result. **No scrim in any state**: nothing outside the box changes.

| Ground | Yellow | Ink |
| - | - | - |
| dark `#1C1C1C` | **12.1** | 1.0 |
| mid grey `#6F6F6F`, the worst | 3.6 | 3.5 |
| mid grey `#808080` | 2.8 | **4.5** |
| white | 1.4 | **17.7** |

Before the first box: 3 `mark` and 1 ink along the edge of each screen, nothing else. The area read before: 1 ink, 1 `mark`, 1 ink, and the hint names `Enter`.

**Translated block.** Opaque, corner 2, padding 2 4, no line around it, in the background taken from the picture.
- Text is black or white, **whichever has more contrast with the block's own ground** (WCAG formula). That gives at least 4.6 on every possible colour. Today's limit, brightness 140, falls to 3.1 on grey and 1.6 on bright green.
- So a wrongly guessed ground looks like a patch and is still read: text and ground always come from the same value, never one from the picture and one from the guess. The patch then has its own visible edge; on a right guess none is wanted.
- Nothing could be sampled: ground `over`, text white.
- `selectionTone` and the three frame colours are no longer needed.

## 6. Settings and first start

720 × 560 inside, 600 × 480 smallest. At the smallest, the place scrolls, side list and message stay. Each place begins with its title.

- **General**: seven rows as in site.md. Shortcut has the hint how to change it, Text size and Start with Windows one hint each.
- **Translation, MyMemory**: Service; Your email (two-line hint); Text on screen is in; Readable languages with *Add a language*. Four rows, the rest stays empty.
- **Translation, AI model**, the longest: Service; Server address; Model; API key with *Remove*; Connection with *Test connection*; Text on screen is in; Readable languages. Seven rows, 80 px free in Turkish. The answer of a test replaces the hint of its row.
- **About**: sign 48, name, version and the update hint, *Check for updates* at the right. Answers replace the hint; *Update now* is then the first button. Rows of 52: How to use, Source code, Log folder, Quit, each with a button. Under a line the privacy words, 12 / 18 `soft`.
- **With a message line**: seven rows still fit, 35 px free.
- **First start**: no side list, padding 28 48 24. Title; *Translate into* as a row; *Try it here* with the keys in the sentence and below it the sentence to translate on `side`, padding 20 24; *Start with Windows* as a row with the hint about ^. At the bottom: privacy in 12 / 18, *All settings*, *Done* (first button). Shortcut taken: key field and reason stand where the sentence "Press ..." was.

## 7. Panel

460 wide, 560 above 400 characters. Header 48 on `side`, drags the window: languages, *Keep open*, *Close*. Sections on `page`, padding 10 8 14 18, `line` between: small heading and *Copy* in one line, text below. Foot: A− A+, 40 × 28. Header and foot never scroll or grow; the sections between scroll together above 85 % of the screen's height. Long words break.

| State | What changes |
| - | - |
| Result | as above, 320 high with three lines |
| Language being changed | small heading says "Translating…", old text stays in `ink`, select and its *Copy* not possible |
| Already in that language | the sentence stands where the translation was, without *Copy* |
| Translation failed | message in place of the translation: warning icon `danger`, first sentence 600, help in `soft`, one first button; then the original |
| Language change failed | the same message above the earlier translation |
| Screen could not be captured | program name in the header, message, *Close*. No foot |
| Unknown language | these words in the header; if it gets narrow, they end in "…", the select never does |

Text at 100 %: 18 and 14. At 200 %: 36 and 28, everything else unchanged; the sample is then 619 high. The size the core calculates for the window (`windows_mgr.rs`) has to follow these measures.

## 8. Contrast themes, movement

`forced-colors: active` turns the tokens into system colours; shadows vanish there, so nothing may depend on one.

```css
@media (forced-colors: active) {
  :root, :root[data-theme='dark'] {
    --page: Canvas; --side: Canvas; --ink: CanvasText; --soft: CanvasText; --line: CanvasText; --edge: ButtonText; --off: GrayText;
    --danger: CanvasText; --on-danger: Canvas; --hover: transparent; --press: transparent; --window-edge: CanvasText;
    --plate: CanvasText; --on-plate: Canvas; --plate-hover: Highlight; --plate-press: Highlight;
    --mark: Highlight; --mark-hover: Highlight; --mark-press: Highlight; --on-mark: HighlightText; --mark-edge: Highlight;
  }
}
```

Marks, switch, first button, key caps and "Remove the key?" need `forced-color-adjust: none`, or their ground is taken away. Pointed at: 1 px `Highlight` outline. **The overlay window** keeps its colours (`forced-color-adjust: none`, `mark` stays `#ffd60a`): it lies on a foreign picture.

Movement: colours of a control 80 ms, knob of the switch 120 ms, nothing else. Windows, panel, bar, notes and frame appear at once. No spinner, no pulse: words say what happens. With `prefers-reduced-motion: reduce` both times are 0.

## 9. Icons

**Fluent UI System Icons** by Microsoft, MIT, github.com/microsoft/fluentui-system-icons, style *regular*, size 16, filled with `currentColor`. Copied as SVG paths into one file of ours, no package; the licence text goes beside them. Needed: `settings`, `local_language`, `info`, `copy`, `checkmark`, `pin`, `dismiss`, `chevron_down`, `arrow_right`, `warning`. An icon stands beside a word; alone only *Close*, arrows, and with a name for screen readers. A− and A+ are letters. The sign of the program is drawn by `desktop-artist-2d`.

## 10. Forbidden here

1. Yellow for anything that is not marked or chosen: no yellow buttons, warnings, decoration.
2. Anything that dims, fades or tints the person's screen.
3. Cards, boxes in boxes, a line around a translated block.
4. A second accent colour, green for good news, the accent of Windows.
5. Text smaller than 12, capitals with letter spacing, a title above 24.
6. Gradients, glass, glow, own shadows, things that move by themselves.
7. Colour as the only sign: weight, line, place or word always says it too.
