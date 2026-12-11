import { useCallback, useEffect, useState } from 'react';
import {
  getAppInfo,
  getSettings,
  hasProviderKey,
  listOcrLanguages,
  openExternal,
  quitApp,
  saveSettings,
  setAutostart,
  setHotkey,
  setProviderKey,
  testProvider,
  toAppError,
} from '../lib/ipc';
import { resolveUiLanguage, setLanguage, t, windowLanguage, type MessageKey } from '../lib/i18n';
import { LANGUAGES, languageLabel, normalizeLang } from '../lib/languages';
import { acceleratorFromEvent } from './hotkey';
import type { AppError, ProviderId, Settings } from '../lib/types';

/**
 * One small window, four groups (F9). Every field applies live — nothing here
 * requires a restart (FR-60), so there is no Save button by design.
 *
 * Choices persist on change; typed fields persist when the field loses focus
 * or on Enter. Saving every keystroke would hand the core half-typed values —
 * `h` is not a valid endpoint, and the core would rightly discard it.
 */
export function SettingsWindow() {
  const [settings, setSettings] = useState<Settings | null>(null);
  const [error, setError] = useState<AppError | null>(null);
  const [ocrLanguages, setOcrLanguages] = useState<string[]>([]);

  useEffect(() => {
    getSettings()
      .then(setSettings)
      .catch((thrown: unknown) => setError(toAppError(thrown)));
    listOcrLanguages()
      .then(setOcrLanguages)
      .catch(() => setOcrLanguages([]));
  }, []);

  /** Optimistic, then reconciled with what the core actually stored. */
  const patch = useCallback((changes: Partial<Settings>) => {
    setSettings((previous) => {
      if (!previous) return previous;
      const next = { ...previous, ...changes };
      saveSettings(next)
        .then((stored) => {
          setSettings(stored);
          setError(null);
        })
        .catch((thrown: unknown) => setError(toAppError(thrown)));
      return next;
    });
  }, []);

  if (!settings) {
    return (
      <div className="p-4 text-sm opacity-70">{error ? error.message : t('settings.loading')}</div>
    );
  }

  // ADR-0009: the interface language applies live. Set before the children
  // render, so this whole render — and every later one — reads it.
  setLanguage(resolveUiLanguage(settings.uiLanguage, windowLanguage().system));

  return (
    <div className="flex flex-col gap-4 p-4 text-sm">
      <Notices settings={settings} />
      <HowTo hotkey={settings.hotkey} />

      {error ? (
        <div className="rounded bg-amber-500/15 px-2 py-1.5 text-xs" role="alert">
          <p>{error.message}</p>
          {error.action ? <p className="mt-0.5 opacity-70">{error.action}</p> : null}
        </div>
      ) : null}

      <Group title={t('group.language')}>
        <Field label={t('field.target')}>
          <LanguageSelect
            value={settings.targetLanguage}
            onChange={(targetLanguage) => {
              if (targetLanguage) patch({ targetLanguage });
            }}
          />
        </Field>
        <Field label={t('field.source')}>
          <LanguageSelect
            value={settings.sourceLanguage}
            allowAuto
            onChange={(sourceLanguage) => patch({ sourceLanguage })}
          />
        </Field>
        {/* FR-34: surfaced here, before a capture fails. */}
        <p className="text-xs opacity-60">
          {ocrLanguages.length > 0
            ? t('ocr.canRead', { list: ocrLanguages.map((code) => languageLabel(code)).join(', ') })
            : t('ocr.none')}
          <button
            type="button"
            className="underline"
            onClick={() => void openExternal('ms-settings:regionlanguage').catch(() => undefined)}
          >
            {t('ocr.add')}
          </button>
        </p>
      </Group>

      <Group title={t('group.capture')}>
        <HotkeyField current={settings.hotkey} onChanged={(hotkey) => patch({ hotkey })} />
        <Field label={t('field.display')}>
          <select
            value={settings.resultDisplayMode}
            onChange={(e) =>
              patch({ resultDisplayMode: e.target.value as Settings['resultDisplayMode'] })
            }
            className={inputClass}
          >
            <option value="both">{t('display.both')}</option>
            <option value="overlay">{t('display.overlay')}</option>
            <option value="panel">{t('display.panel')}</option>
          </select>
        </Field>
      </Group>

      <Group title={t('group.translation')}>
        <Field label={t('field.service')}>
          <select
            value={settings.provider}
            onChange={(e) => patch({ provider: e.target.value as ProviderId })}
            className={inputClass}
          >
            <option value="mymemory">{t('provider.mymemory')}</option>
            <option value="deepl">{t('provider.deepl')}</option>
            <option value="google">{t('provider.google')}</option>
            <option value="libretranslate">{t('provider.libretranslate')}</option>
            <option value="llm">{t('provider.llm')}</option>
          </select>
        </Field>
        <ProviderFields settings={settings} patch={patch} />
      </Group>

      <Group title={t('group.general')}>
        <Field label={t('field.uiLanguage')}>
          <select
            value={settings.uiLanguage}
            onChange={(e) => patch({ uiLanguage: e.target.value as Settings['uiLanguage'] })}
            className={inputClass}
          >
            <option value="system">{t('uiLanguage.system')}</option>
            {/* Each language in its own name: someone who can't read the
                current one must still find theirs. */}
            <option value="en">English</option>
            <option value="tr">Türkçe</option>
          </select>
        </Field>
        <Toggle
          label={t('field.autostart')}
          checked={settings.startWithWindows}
          onChange={(enabled) => {
            // The core returns the state read back from the registry, not the
            // request — another tool may have removed the entry (F2).
            setAutostart(enabled)
              .then((actual) => setSettings((s) => (s ? { ...s, startWithWindows: actual } : s)))
              .catch((thrown: unknown) => setError(toAppError(thrown)));
          }}
        />
        <Field label={t('field.theme')}>
          <select
            value={settings.theme}
            onChange={(e) => patch({ theme: e.target.value as Settings['theme'] })}
            className={inputClass}
          >
            <option value="system">{t('theme.system')}</option>
            <option value="light">{t('theme.light')}</option>
            <option value="dark">{t('theme.dark')}</option>
          </select>
        </Field>
      </Group>

      <About />
    </div>
  );
}

/** Anything that makes the app work less than fully — a settings file that
 * had to be reset, no shortcut registered — stated where it can be fixed.
 * Re-read on every change, so a fix clears its notice. */
function Notices({ settings }: { settings: Settings }) {
  const [reasons, setReasons] = useState<string[]>([]);
  useEffect(() => {
    getAppInfo()
      .then((info) => setReasons(info.degradedReasons))
      .catch(() => undefined);
  }, [settings]);

  if (reasons.length === 0) return null;
  return (
    <div
      role="alert"
      className="flex flex-col gap-1 rounded-md border border-amber-500/50 bg-amber-500/10 p-3 text-xs"
    >
      {reasons.map((reason) => (
        <p key={reason}>{reason}</p>
      ))}
    </div>
  );
}

const REPO_URL = 'https://github.com/erenisci/on-screen-translator';

/** Version, licence, privacy, and the way out — the questions a tray app
 * with no main window otherwise leaves unanswered. */
function About() {
  const [version, setVersion] = useState<string | null>(null);
  useEffect(() => {
    getAppInfo()
      .then((info) => setVersion(info.version))
      .catch(() => undefined);
  }, []);

  return (
    <Group title={t('group.about')}>
      <p className="text-xs leading-relaxed opacity-70">
        {t('about.text', { version: version ? ` ${version}` : '' })}
      </p>
      <div className="flex items-center justify-between gap-3">
        <button
          type="button"
          className="text-xs underline opacity-80"
          onClick={() => void openExternal(REPO_URL).catch(() => undefined)}
        >
          {t('about.source')}
        </button>
        <button
          type="button"
          className="rounded bg-black/10 px-2 py-0.5 hover:bg-black/20 dark:bg-white/10 dark:hover:bg-white/20"
          onClick={() => void quitApp().catch(() => undefined)}
        >
          {t('about.quit')}
        </button>
      </div>
      <p className="text-xs opacity-50">{t('about.tray')}</p>
    </Group>
  );
}

const inputClass =
  'w-64 rounded border border-black/15 bg-transparent px-2 py-1 dark:border-white/15 dark:bg-zinc-900';

/** The whole manual, where a first-time user will see it. */
function HowTo({ hotkey }: { hotkey: string }) {
  return (
    <section className="rounded-lg bg-sky-500/10 px-3 py-2.5 text-xs leading-relaxed">
      <p className="mb-1 text-sm font-semibold">{t('howto.title')}</p>
      <ol className="list-decimal pl-4">
        <li>
          {t('howto.step1.before')}
          <Kbd>{hotkey}</Kbd>
          {t('howto.step1.after')}
        </li>
        <li>{t('howto.step2')}</li>
        <li>
          {t('howto.step3.before')}
          <Kbd>Esc</Kbd>
          {t('howto.step3.after')}
        </li>
      </ol>
      <p className="mt-1 opacity-70">{t('howto.tray')}</p>
    </section>
  );
}

function Kbd({ children }: { children: React.ReactNode }) {
  return (
    <kbd className="rounded border border-black/20 bg-white/60 px-1 font-mono text-[11px] dark:border-white/20 dark:bg-black/30">
      {children}
    </kbd>
  );
}

function Group({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <section className="flex flex-col gap-2">
      <h2 className="text-xs font-semibold uppercase tracking-wide opacity-50">{title}</h2>
      {children}
    </section>
  );
}

function Field({ label, children }: { label: string; children: React.ReactNode }) {
  return (
    <label className="flex items-center justify-between gap-3">
      <span className="opacity-80">{label}</span>
      {children}
    </label>
  );
}

function Toggle({
  label,
  checked,
  onChange,
}: {
  label: string;
  checked: boolean;
  onChange: (checked: boolean) => void;
}) {
  return (
    <label className="flex items-center justify-between gap-3">
      <span className="opacity-80">{label}</span>
      <input type="checkbox" checked={checked} onChange={(e) => onChange(e.target.checked)} />
    </label>
  );
}

/** `null` means automatic, and is only offered when `allowAuto` is set. */
function LanguageSelect({
  value,
  allowAuto,
  onChange,
}: {
  value: string | null;
  allowAuto?: boolean;
  onChange: (code: string | null) => void;
}) {
  const code = value === null ? '' : normalizeLang(value);
  const known = code === '' || LANGUAGES.some((l) => l.code === code);
  return (
    <select
      value={code}
      onChange={(e) => onChange(e.target.value === '' ? null : e.target.value)}
      className={inputClass}
    >
      {allowAuto ? <option value="">{t('lang.auto')}</option> : null}
      {!known && value ? <option value={code}>{value}</option> : null}
      {LANGUAGES.map((language) => (
        <option key={language.code} value={language.code}>
          {languageLabel(language.code)}
        </option>
      ))}
    </select>
  );
}

/** A text input that reports its value when the user is done with it. */
function TextField({
  value,
  onCommit,
  placeholder,
  type = 'text',
}: {
  value: string | null;
  onCommit: (value: string | null) => void;
  placeholder?: string;
  type?: 'text' | 'url' | 'email';
}) {
  const [draft, setDraft] = useState(value ?? '');
  useEffect(() => setDraft(value ?? ''), [value]);

  const commit = () => {
    const next = draft.trim() === '' ? null : draft.trim();
    if (next !== value) onCommit(next);
  };

  return (
    <input
      type={type}
      value={draft}
      onChange={(e) => setDraft(e.target.value)}
      onBlur={commit}
      onKeyDown={(e) => {
        if (e.key === 'Enter') e.currentTarget.blur();
      }}
      placeholder={placeholder}
      spellCheck={false}
      className={inputClass}
    />
  );
}

/**
 * FR-12: a conflicting binding must fail visibly and keep the previous one.
 * The core is the authority on what is actually registered, so we render what
 * it reports rather than what the user pressed.
 *
 * Recording a key press is both easier and less error-prone than asking
 * someone to type "Alt+Shift+T".
 */
function HotkeyField({
  current,
  onChanged,
}: {
  current: string;
  onChanged: (hotkey: string) => void;
}) {
  const [recording, setRecording] = useState(false);
  const [message, setMessage] = useState<string | null>(null);

  const apply = useCallback(
    (accelerator: string) => {
      setRecording(false);
      if (accelerator === current) return;
      setHotkey(accelerator)
        .then((result) => {
          setMessage(result.ok ? null : result.message);
          if (result.ok) onChanged(result.active);
        })
        .catch((thrown: unknown) => setMessage(toAppError(thrown).message));
    },
    [current, onChanged],
  );

  return (
    <div className="flex flex-col gap-1">
      <Field label={t('field.shortcut')}>
        <button
          type="button"
          onClick={() => {
            setRecording(true);
            setMessage(null);
          }}
          onBlur={() => setRecording(false)}
          onKeyDown={(event) => {
            if (!recording) return;
            event.preventDefault();
            if (event.key === 'Escape') {
              setRecording(false);
              return;
            }
            const accelerator = acceleratorFromEvent(event);
            if (accelerator) apply(accelerator);
          }}
          className={`${inputClass} text-left ${recording ? 'ring-2 ring-sky-500' : ''}`}
        >
          {recording ? t('shortcut.recording') : current}
        </button>
      </Field>
      {message ? <p className="text-xs text-amber-600">{message}</p> : null}
    </div>
  );
}

const KEY_PAGES: Partial<Record<ProviderId, { label: MessageKey; url: string }>> = {
  deepl: { label: 'keyPage.deepl', url: 'https://www.deepl.com/pro-api' },
  google: { label: 'keyPage.google', url: 'https://cloud.google.com/translate' },
  libretranslate: { label: 'keyPage.libretranslate', url: 'https://portal.libretranslate.com' },
};

function ProviderFields({
  settings,
  patch,
}: {
  settings: Settings;
  patch: (changes: Partial<Settings>) => void;
}) {
  const provider = settings.provider;
  const keyPage = KEY_PAGES[provider];

  return (
    <>
      {provider === 'mymemory' ? (
        <>
          <Field label={t('field.email')}>
            <TextField
              type="email"
              value={settings.mymemoryEmail}
              onCommit={(mymemoryEmail) => patch({ mymemoryEmail })}
              placeholder={t('mymemory.placeholder')}
            />
          </Field>
          <p className="text-xs opacity-60">{t('mymemory.note')}</p>
        </>
      ) : null}

      {provider === 'libretranslate' ? (
        <Field label={t('field.server')}>
          <TextField
            type="url"
            value={settings.libretranslateEndpoint}
            onCommit={(libretranslateEndpoint) => patch({ libretranslateEndpoint })}
            placeholder="https://libretranslate.com"
          />
        </Field>
      ) : null}

      {provider === 'llm' ? (
        <>
          <Field label={t('field.endpoint')}>
            <TextField
              type="url"
              value={settings.llmEndpoint}
              onCommit={(llmEndpoint) => patch({ llmEndpoint })}
              placeholder="https://api.openai.com/v1"
            />
          </Field>
          <Field label={t('field.model')}>
            <TextField
              value={settings.llmModel}
              onCommit={(llmModel) => patch({ llmModel })}
              placeholder={t('model.placeholder')}
            />
          </Field>
        </>
      ) : null}

      {provider !== 'mymemory' ? <ProviderKeyField provider={provider} /> : null}

      <div className="flex items-center gap-3 text-xs">
        <TestButton provider={provider} />
        {keyPage ? (
          <button
            type="button"
            className="underline opacity-70"
            onClick={() => void openExternal(keyPage.url).catch(() => undefined)}
          >
            {t(keyPage.label)}
          </button>
        ) : null}
      </div>
    </>
  );
}

/**
 * The key never round-trips into the webview (invariant 7, FR-62): we ask the
 * core whether one is set, and only ever write.
 */
function ProviderKeyField({ provider }: { provider: ProviderId }) {
  const [isSet, setIsSet] = useState(false);
  const [draft, setDraft] = useState('');
  const [status, setStatus] = useState<string | null>(null);

  useEffect(() => {
    setDraft('');
    setStatus(null);
    hasProviderKey(provider)
      .then(setIsSet)
      .catch(() => setIsSet(false));
  }, [provider]);

  const save = () => {
    if (draft.trim() === '') return;
    setProviderKey(provider, draft)
      .then(() => {
        setIsSet(true);
        setDraft('');
        setStatus(t('key.saved'));
      })
      .catch((thrown: unknown) => setStatus(toAppError(thrown).message));
  };

  const optional = provider === 'libretranslate' || provider === 'llm';

  return (
    <div className="flex flex-col gap-1">
      <Field label={optional ? t('key.labelOptional') : t('key.label')}>
        <input
          type="password"
          value={draft}
          onChange={(e) => setDraft(e.target.value)}
          onBlur={save}
          onKeyDown={(e) => {
            if (e.key === 'Enter') e.currentTarget.blur();
          }}
          className={inputClass}
          placeholder={isSet ? t('key.placeholderSaved') : t('key.placeholder')}
          autoComplete="off"
        />
      </Field>
      {isSet ? (
        <button
          type="button"
          className="self-end text-xs underline opacity-60"
          onClick={() =>
            setProviderKey(provider, '')
              .then(() => {
                setIsSet(false);
                setStatus(t('key.removed'));
              })
              .catch((thrown: unknown) => setStatus(toAppError(thrown).message))
          }
        >
          {t('key.remove')}
        </button>
      ) : null}
      {status ? <p className="text-xs opacity-70">{status}</p> : null}
    </div>
  );
}

/** FR-63: a real round trip with a fixed sample — never screen content. */
function TestButton({ provider }: { provider: ProviderId }) {
  const [state, setState] = useState<{ ok: boolean; message: string } | 'testing' | null>(null);
  useEffect(() => setState(null), [provider]);

  return (
    <>
      <button
        type="button"
        disabled={state === 'testing'}
        onClick={() => {
          setState('testing');
          testProvider(provider)
            .then(setState)
            .catch((thrown: unknown) =>
              setState({ ok: false, message: toAppError(thrown).message }),
            );
        }}
        className="rounded bg-black/10 px-2 py-0.5 hover:bg-black/20 disabled:opacity-50 dark:bg-white/10 dark:hover:bg-white/20"
      >
        {t('test.button')}
      </button>
      {state === 'testing' ? <span className="opacity-60">{t('test.running')}</span> : null}
      {state && state !== 'testing' ? (
        <span className={state.ok ? 'text-emerald-600' : 'text-amber-600'}>{state.message}</span>
      ) : null}
    </>
  );
}
