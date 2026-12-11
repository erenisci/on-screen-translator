/**
 * The IPC contract, mirrored for the frontend.
 *
 * Hand-authored mirror of the Rust types, kept in step with
 * docs/architecture/api.md by hand. Generating it from Rust is TD-13.
 */

/** BCP-47 language tag, e.g. "en", "tr", "pt-BR". */
export type LangTag = string;

/**
 * A rectangle. The unit is NOT implied by this type — it is implied by the
 * variable name. See docs/engineering/naming-conventions.md: every coordinate
 * is named `_physical` (physical pixels, virtual-desktop space, origin may be
 * negative) or `_css` (CSS pixels inside a webview).
 */
export interface Rect {
  x: number;
  y: number;
  w: number;
  h: number;
}

export interface Point {
  x: number;
  y: number;
}

export interface MonitorInfo {
  id: string;
  /** Physical pixels, virtual-desktop space. */
  bounds: Rect;
  /** 1.0 = 100%, 1.5 = 150%. */
  scaleFactor: number;
  isPrimary: boolean;
}

export interface CaptureFrameInfo {
  /** The full virtual desktop, physical pixels. x/y may be negative. */
  virtualBounds: Rect;
  monitors: MonitorInfo[];
  /** "otr://frame/<session-id>" — served by the core, never a base64 payload. */
  frameUrl: string;
  sessionId: string;
  /** The overlay window's own scale factor, used for every CSS<->physical conversion. */
  scaleFactor: number;
}

export interface OcrLine {
  text: string;
  /** Frame coordinates: physical pixels, virtual-desktop space. */
  bbox: Rect;
  /**
   * 0.0 - 1.0, or `null` when the engine does not report one.
   *
   * `Windows.Media.Ocr` reports no confidence at all, so every line from the
   * v1 engine carries `null`. Treat it as "unknown", never as "low" — see
   * docs/project/tech-debt.md TD-09.
   */
  confidence: number | null;
  /** Groups lines into paragraphs. Contiguous, starting at 0. */
  blockId: number;
}

/** What `recognize_region` returns: OCR only, no translation. */
export interface OcrResult {
  lines: OcrLine[];
  /**
   * Lines joined into paragraphs — blocks separated by a blank line, lines
   * within a block joined with a space. This is what gets translated.
   */
  fullText: string;
  /** BCP-47 as the engine reports it, e.g. "en-US". */
  sourceLang: LangTag;
  /** Which engine produced this, for bug reports. */
  engine: string;
}

/**
 * One translated **block** (paragraph), not one OCR line: a sentence that
 * wraps over three lines is translated as one sentence and drawn over the
 * union of those lines (ADR-0006).
 */
export interface TranslatedLine {
  /** Physical pixels, virtual-desktop space: the union of the block's lines. */
  bbox: Rect;
  source: string;
  translated: string;
  /** The least certain line's confidence; `null` when the engine reports none. */
  confidence: number | null;
  /** Average height of the source lines, physical pixels. Sizes the font. */
  lineHeight: number;
  /** RGB of the background behind the source text; null when unknown. */
  background: [number, number, number] | null;
}

export interface TranslateResult {
  /** The user's override, the language detected from the text, or "auto". */
  sourceLang: LangTag;
  targetLang: LangTag;
  /**
   * Empty when `error` is set, when `sameLanguage`, when !alignmentOk, or (in
   * what `translate_region` returns) when the display mode is "panel".
   */
  lines: TranslatedLine[];
  fullSource: string;
  /** Empty when `error` is set. */
  fullTranslation: string;
  /**
   * false => translated segments could not be matched back onto blocks.
   * The overlay MUST NOT render in place; the panel carries the translation.
   * See docs/project/tech-debt.md TD-06.
   */
  alignmentOk: boolean;
  /** The text is already in the target language; nothing was sent (FR-43). */
  sameLanguage: boolean;
  provider: ProviderId;
  /**
   * Translation failed. The source text above is still valid and must stay
   * visible and copyable (invariant 9).
   */
  error: AppError | null;
  timings: { ocrMs: number; translateMs: number; totalMs: number };
}

export type ResultDisplayMode = 'overlay' | 'panel' | 'both';
export type ThemePreference = 'system' | 'light' | 'dark';
export type ProviderId = 'mymemory' | 'libretranslate' | 'deepl' | 'google' | 'llm';

export interface Settings {
  schemaVersion: number;
  targetLanguage: LangTag;
  /** null = auto-detect. */
  sourceLanguage: LangTag | null;
  hotkey: string;
  resultDisplayMode: ResultDisplayMode;
  provider: ProviderId;
  llmEndpoint: string | null;
  llmModel: string | null;
  /** A self-hosted LibreTranslate server; null = libretranslate.com, which needs a key. */
  libretranslateEndpoint: string | null;
  /** Optional; raises MyMemory's free daily allowance tenfold. */
  mymemoryEmail: string | null;
  startWithWindows: boolean;
  theme: ThemePreference;
  /** 'system' follows the Windows display language (ADR-0009). */
  uiLanguage: 'system' | 'en' | 'tr';
  logLevel: string;
}

export interface ProviderHealth {
  ok: boolean;
  message: string;
}

export interface HotkeyResult {
  ok: boolean;
  /** The binding actually in effect — the previous one if registration failed. */
  active: string;
  message: string | null;
}

export interface AppInfo {
  version: string;
  hotkey: string;
  degradedReasons: string[];
}

/** Stable, machine-readable. The UI matches on these, never on `message`. */
export type ErrorCode =
  | 'CAPTURE_FAILED'
  | 'NO_TEXT_FOUND'
  | 'OCR_LANG_MISSING'
  | 'OCR_FAILED'
  | 'PROVIDER_UNCONFIGURED'
  | 'PROVIDER_AUTH'
  | 'PROVIDER_RATE_LIMIT'
  | 'PROVIDER_UNAVAILABLE'
  | 'HOTKEY_CONFLICT'
  | 'SETTINGS_CORRUPT'
  | 'INTERNAL';

export interface AppError {
  code: ErrorCode;
  /** User-facing: what happened. */
  message: string;
  /** User-facing: what to do about it. */
  action?: string;
  actionUrl?: string;
  /** Technical context for the log. Never shown by default, never contains secrets. */
  detail?: string;
}

export interface ProgressEvent {
  stage: 'ocr' | 'translate';
  elapsedMs: number;
}
