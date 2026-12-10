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
      <div className="p-4 text-sm opacity-70">{error ? error.message : 'Loading settings…'}</div>
    );
  }

  return (
    <div className="flex flex-col gap-4 p-4 text-sm">
      <HowTo hotkey={settings.hotkey} />

      {error ? (
        <div className="rounded bg-amber-500/15 px-2 py-1.5 text-xs" role="alert">
          <p>{error.message}</p>
          {error.action ? <p className="mt-0.5 opacity-70">{error.action}</p> : null}
        </div>
      ) : null}

      <Group title="Language">
        <Field label="Translate into">
          <LanguageSelect
            value={settings.targetLanguage}
            onChange={(targetLanguage) => {
              if (targetLanguage) patch({ targetLanguage });
            }}
          />
        </Field>
        <Field label="Text on screen is in">
          <LanguageSelect
            value={settings.sourceLanguage}
            allowAuto
            onChange={(sourceLanguage) => patch({ sourceLanguage })}
          />
        </Field>
        {/* FR-34: surfaced here, before a capture fails. */}
        <p className="text-xs opacity-60">
          {ocrLanguages.length > 0
            ? `Windows can read: ${ocrLanguages.map(languageLabel).join(', ')}. `
            : 'Windows has no text-recognition language installed. '}
          <button
            type="button"
            className="underline"
            onClick={() => void openExternal('ms-settings:regionlanguage').catch(() => undefined)}
          >
            Add a language
          </button>
        </p>
      </Group>

      <Group title="Capture">
        <HotkeyField current={settings.hotkey} onChanged={(hotkey) => patch({ hotkey })} />
        <Field label="Show the translation">
          <select
            value={settings.resultDisplayMode}
            onChange={(e) =>
              patch({ resultDisplayMode: e.target.value as Settings['resultDisplayMode'] })
            }
            className={inputClass}
          >
            <option value="both">On the text, and in a panel</option>
            <option value="overlay">On the text only</option>
            <option value="panel">In a panel only</option>
          </select>
        </Field>
      </Group>

      <Group title="Translation">
        <Field label="Service">
          <select
            value={settings.provider}
            onChange={(e) => patch({ provider: e.target.value as ProviderId })}
            className={inputClass}
          >
            <option value="mymemory">MyMemory — free, no key</option>
            <option value="deepl">DeepL — your API key</option>
            <option value="google">Google Cloud — your API key</option>
            <option value="libretranslate">LibreTranslate — your server</option>
            <option value="llm">AI model — OpenAI-compatible</option>
          </select>
        </Field>
        <ProviderFields settings={settings} patch={patch} />
      </Group>

      <Group title="General">
        <Toggle
          label="Start with Windows"
          checked={settings.startWithWindows}
          onChange={(enabled) => {
            // The core returns the state read back from the registry, not the
            // request — another tool may have removed the entry (F2).
            setAutostart(enabled)
              .then((actual) => setSettings((s) => (s ? { ...s, startWithWindows: actual } : s)))
              .catch((thrown: unknown) => setError(toAppError(thrown)));
          }}
        />
        <Field label="Theme">
          <select
            value={settings.theme}
            onChange={(e) => patch({ theme: e.target.value as Settings['theme'] })}
            className={inputClass}
          >
            <option value="system">Follow Windows</option>
            <option value="light">Light</option>
            <option value="dark">Dark</option>
          </select>
        </Field>
      </Group>

      <About />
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
    <Group title="About">
      <p className="text-xs leading-relaxed opacity-70">
        on-screen-translator{version ? ` ${version}` : ''} — free and open source (MIT). No account,
        no ads, no tracking. The screen image never leaves this computer; only the recognized text
        is sent, and only to the service chosen above.
      </p>
      <div className="flex items-center justify-between gap-3">
        <button
          type="button"
          className="text-xs underline opacity-80"
          onClick={() => void openExternal(REPO_URL).catch(() => undefined)}
        >
          Source code, help and updates
        </button>
        <button
          type="button"
          className="rounded bg-black/10 px-2 py-0.5 hover:bg-black/20 dark:bg-white/10 dark:hover:bg-white/20"
          onClick={() => void quitApp().catch(() => undefined)}
        >
          Quit the app
        </button>
      </div>
      <p className="text-xs opacity-50">
        Closing this window keeps the app running in the tray, ready for the shortcut.
      </p>
    </Group>
  );
}

const inputClass =
  'w-60 rounded border border-black/15 bg-transparent px-2 py-1 dark:border-white/15 dark:bg-zinc-900';

/** The whole manual, where a first-time user will see it. */
function HowTo({ hotkey }: { hotkey: string }) {
  return (
    <section className="rounded-lg bg-sky-500/10 px-3 py-2.5 text-xs leading-relaxed">
      <p className="mb-1 text-sm font-semibold">How to use</p>
      <ol className="list-decimal pl-4">
        <li>
          Press <Kbd>{hotkey}</Kbd> anywhere — or click the tray icon.
        </li>
        <li>Drag a box around the text you want to read.</li>
        <li>
          The translation appears on top of it. Press <Kbd>Esc</Kbd> to close.
        </li>
      </ol>
      <p className="mt-1 opacity-70">
        This window can be closed — the app keeps running in the tray. Find it again from the tray
        icon (click ^ next to the clock if it's hidden).
      </p>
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
      {allowAuto ? <option value="">Detect automatically</option> : null}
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
 * someone to type "Ctrl+Shift+T".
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
      <Field label="Shortcut">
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
          {recording ? 'Press the new shortcut…' : current}
        </button>
      </Field>
      {message ? <p className="text-xs text-amber-600">{message}</p> : null}
    </div>
  );
}

const KEY_PAGES: Partial<Record<ProviderId, { label: string; url: string }>> = {
  deepl: { label: 'Get a free DeepL API key', url: 'https://www.deepl.com/pro-api' },
  google: { label: 'Get a Google Cloud key', url: 'https://cloud.google.com/translate' },
  libretranslate: { label: 'Get a LibreTranslate key', url: 'https://portal.libretranslate.com' },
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
          <Field label="Your email (optional)">
            <TextField
              type="email"
              value={settings.mymemoryEmail}
              onCommit={(mymemoryEmail) => patch({ mymemoryEmail })}
              placeholder="raises the daily limit"
            />
          </Field>
          <p className="text-xs opacity-60">
            Free for about 5,000 characters a day. Adding an email raises that to 50,000; it is sent
            to MyMemory only.
          </p>
        </>
      ) : null}

      {provider === 'libretranslate' ? (
        <Field label="Server">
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
          <Field label="Endpoint">
            <TextField
              type="url"
              value={settings.llmEndpoint}
              onCommit={(llmEndpoint) => patch({ llmEndpoint })}
              placeholder="https://api.openai.com/v1"
            />
          </Field>
          <Field label="Model">
            <TextField
              value={settings.llmModel}
              onCommit={(llmModel) => patch({ llmModel })}
              placeholder="e.g. gpt-4o-mini"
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
            {keyPage.label}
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
        setStatus('Key saved.');
      })
      .catch((thrown: unknown) => setStatus(toAppError(thrown).message));
  };

  const optional = provider === 'libretranslate' || provider === 'llm';

  return (
    <div className="flex flex-col gap-1">
      <Field label={optional ? 'API key (if needed)' : 'API key'}>
        <input
          type="password"
          value={draft}
          onChange={(e) => setDraft(e.target.value)}
          onBlur={save}
          onKeyDown={(e) => {
            if (e.key === 'Enter') e.currentTarget.blur();
          }}
          className={inputClass}
          placeholder={isSet ? '•••••••• saved' : 'Paste your key'}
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
                setStatus('Key removed.');
              })
              .catch((thrown: unknown) => setStatus(toAppError(thrown).message))
          }
        >
          Remove saved key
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
        Test connection
      </button>
      {state === 'testing' ? <span className="opacity-60">Testing…</span> : null}
      {state && state !== 'testing' ? (
        <span className={state.ok ? 'text-emerald-600' : 'text-amber-600'}>{state.message}</span>
      ) : null}
    </>
  );
}
