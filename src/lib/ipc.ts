/**
 * The ONE door between the frontend and the Rust core (invariant 8).
 *
 * No component calls `invoke` directly — eslint enforces this via
 * no-restricted-imports. One module means the whole IPC surface is greppable,
 * mockable in tests, and auditable against docs/api.md.
 *
 * The frontend has no network, no filesystem, and no OS access. Everything it
 * needs beyond drawing happens here.
 */

import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { t } from './i18n';
import type {
  AppError,
  AppInfo,
  CaptureFrameInfo,
  ErrorCode,
  LangTag,
  PanelContent,
  ProgressEvent,
  ProviderHealth,
  ProviderId,
  ProviderStatus,
  Rect,
  Settings,
  SettingsPlace,
  HotkeyResult,
  TranslateResult,
  UpdateCheck,
} from './types';

const KNOWN_CODES: readonly ErrorCode[] = [
  'CAPTURE_FAILED',
  'NO_TEXT_FOUND',
  'OCR_LANG_MISSING',
  'OCR_FAILED',
  'PROVIDER_UNCONFIGURED',
  'PROVIDER_ADDRESS',
  'PROVIDER_AUTH',
  'PROVIDER_RATE_LIMIT',
  'PROVIDER_UNAVAILABLE',
  'HOTKEY_CONFLICT',
  'SETTINGS_CORRUPT',
  'UPDATE_FAILED',
  'INTERNAL',
];

function isAppError(value: unknown): value is AppError {
  if (typeof value !== 'object' || value === null) return false;
  const candidate = value as Record<string, unknown>;
  return (
    typeof candidate.code === 'string' &&
    KNOWN_CODES.includes(candidate.code as ErrorCode) &&
    typeof candidate.message === 'string'
  );
}

/**
 * Normalize anything a rejected command can throw into an AppError.
 *
 * The core always rejects with an AppError, but a transport-level failure (the
 * window closing mid-call) can surface as a bare string. Components match on
 * `code` and must never have to guess, so everything becomes typed here.
 */
export function toAppError(thrown: unknown): AppError {
  if (isAppError(thrown)) return thrown;
  return {
    code: 'INTERNAL',
    message: t('error.unexpected'),
    action: t('error.unexpectedAction'),
    detail: typeof thrown === 'string' ? thrown : String(thrown),
  };
}

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (thrown) {
    throw toAppError(thrown);
  }
}

/* -------------------------------------------------------------- capture ---- */

export const getCaptureFrame = () => call<CaptureFrameInfo>('get_capture_frame');

/**
 * The main pipeline call. `rect_physical` is physical pixels in virtual-desktop
 * space — convert with src/lib/coords.ts and nowhere else (invariant 1).
 */
export const translateRegion = (rect_physical: Rect) =>
  call<TranslateResult>('translate_region', { rect: rect_physical });

/**
 * The stored text again, in `target`: no new capture, no new reading (FR-54).
 * The target becomes the person's language. Also serves *Try again*.
 */
export const retranslate = (target: LangTag) => call<TranslateResult>('retranslate', { target });

/** Both end the capture, and close the panel too unless it is kept open. */
export const cancelCapture = () => call<void>('cancel_capture');
export const closeOverlay = () => call<void>('close_overlay');
export const closePanel = () => call<void>('close_panel');
/** From the result bar: the panel with the result that is on the screen. */
export const showPanel = () => call<void>('show_panel');

/**
 * What the panel shows, for a panel that has just opened.
 *
 * It also hears `otr://result` and `otr://panel-fault`, but a window that
 * finishes loading after the core sent them would come up blank, so it asks
 * once and listens from then on.
 */
export const getPanelContent = () => call<PanelContent>('get_panel_content');

/* ------------------------------------------------------------- settings ---- */

export const getSettings = () => call<Settings>('get_settings');

/**
 * Changes only what stands in `patch`; `null` empties a field that may be
 * empty. The whole settings are never written back, or a window would undo
 * what was changed in another one.
 */
export const updateSettings = (patch: Partial<Settings>) =>
  call<Settings>('update_settings', { patch });

/**
 * Write a provider key. It goes straight to Windows Credential Manager and is
 * never echoed back — ask getProviderStatus() to show "configured" in the UI
 * without the key ever living in the webview (FR-62, invariant 7).
 */
export const setProviderKey = (provider: ProviderId, key: string) =>
  call<void>('set_provider_key', { provider, key });

/**
 * How a service stands with the saved settings: key ready, key saved for
 * another address, and what would keep it from working. Makes no request.
 * Ask again after saving an address or a key.
 */
export const getProviderStatus = (provider: ProviderId) =>
  call<ProviderStatus>('get_provider_status', { provider });

export const clearProviderKey = (provider: ProviderId) =>
  call<void>('clear_provider_key', { provider });

export const testProvider = (provider: ProviderId) =>
  call<ProviderHealth>('test_provider', { provider });

/** One request to GitHub Releases, only when the user presses the button (ADR-0010). */
export const checkUpdate = () => call<UpdateCheck>('check_update');

/** Installs what the last check found; on success the app closes and restarts. */
export const installUpdate = () => call<void>('install_update');

export const setHotkey = (accelerator: string) => call<HotkeyResult>('set_hotkey', { accelerator });

export const setAutostart = (enabled: boolean) => call<boolean>('set_autostart', { enabled });

export const listOcrLanguages = () => call<LangTag[]>('list_ocr_languages');

/* -------------------------------------------------------------- utility ---- */

export const copyToClipboard = (text: string) => call<void>('copy_to_clipboard', { text });
/** Without a place: General, or where it stands if it is open. */
export const openSettings = (place?: SettingsPlace) =>
  call<void>('open_settings', place ? { place } : undefined);
/** Asked once, when the page of Settings starts. */
export const getSettingsPlace = () => call<SettingsPlace>('get_settings_place');
/** *Done* in the first view. A page cannot close its own window. */
export const closeSettings = () => call<void>('close_settings');
export const openLogFolder = () => call<void>('open_log_folder');
export const openExternal = (url: string) => call<void>('open_external', { url });
export const getAppInfo = () => call<AppInfo>('get_app_info');
export const quitApp = () => call<void>('quit_app');

/* --------------------------------------------------------------- events ---- */

export const onProgress = (handler: (event: ProgressEvent) => void): Promise<UnlistenFn> =>
  listen<ProgressEvent>('otr://progress', (e) => handler(e.payload));

export const onSettingsChanged = (handler: (settings: Settings) => void): Promise<UnlistenFn> =>
  listen<Settings>('otr://settings-changed', (e) => handler(e.payload));

/** Settings is open already and shall show another place. */
export const onSettingsPlace = (handler: (place: SettingsPlace) => void): Promise<UnlistenFn> =>
  listen<SettingsPlace>('otr://settings-place', (e) => handler(e.payload));

export const onResult = (handler: (result: TranslateResult) => void): Promise<UnlistenFn> =>
  listen<TranslateResult>('otr://result', (e) => handler(e.payload));

/** The panel was closed, in any way, while the overlay still stands. */
export const onPanelClosed = (handler: () => void): Promise<UnlistenFn> =>
  listen('otr://panel-closed', () => handler());

/** The screen could not be captured: there is no overlay, and the panel says so. */
export const onPanelFault = (handler: (error: AppError) => void): Promise<UnlistenFn> =>
  listen<AppError>('otr://panel-fault', (e) => handler(e.payload));
