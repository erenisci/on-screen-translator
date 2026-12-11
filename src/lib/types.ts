/**
 * The IPC contract, as the frontend sees it.
 *
 * Every type that crosses the IPC boundary is generated from its Rust
 * definition into `types.gen.ts` by `cargo test` (ts-rs, TD-13), and CI fails
 * when that file is stale. Don't edit it: change the Rust type, run
 * `cargo test`, commit both. This file only adds names the frontend wants.
 *
 * A `Rect` carries no unit of its own; the variable name does. Every
 * coordinate is named `_physical` (physical pixels, virtual-desktop space,
 * origin may be negative) or `_css` (CSS pixels inside a webview) — see
 * docs/engineering/naming-conventions.md.
 */
import type { Settings } from './types.gen';

export type * from './types.gen';

/** BCP-47 language tag, e.g. "en", "tr", "pt-BR". */
export type LangTag = string;

export type ResultDisplayMode = Settings['resultDisplayMode'];
export type ThemePreference = Settings['theme'];

/** Frontend-only: a point in whichever space its name says. */
export interface Point {
  x: number;
  y: number;
}
