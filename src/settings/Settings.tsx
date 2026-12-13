import { useCallback, useEffect, useState } from 'react';
import {
  checkUpdate,
  getAppInfo,
  getSettings,
  hasProviderKey,
  installUpdate,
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
import { TEXT_SCALES } from '../lib/textScale';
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
    <div className="flex flex-col gap-5 px-5 py-4 text-sm">
      <Notices settings={settings} />
      <HowTo hotkey={settings.hotkey} />

      {error ? (
        <div className="rounded-lg bg-amber-500/15 px-3 py-2 text-xs" role="alert">
          <p>{error.message}</p>
          {error.action ? <p className="mt-0.5 opacity-70">{error.action}</p> : null}
        </div>
      ) : null}

      <Group title={t('group.language')}>
        <Row label={t('field.target')}>
          <LanguageSelect
            value={settings.targetLanguage}
            onChange={(targetLanguage) => {
              if (targetLanguage) patch({ targetLanguage });
            }}
          />
        </Row>
        <Row label={t('field.source')}>
          <LanguageSelect
            value={settings.sourceLanguage}
            allowAuto
            onChange={(sourceLanguage) => patch({ sourceLanguage })}
          />
        </Row>
        {/* FR-34: surfaced here, before a capture fails. */}
        <Row
          as="div"
          label={t('field.ocr')}
          hint={
            ocrLanguages.length > 0
              ? t('ocr.canRead', {
                  list: ocrLanguages.map((code) => languageLabel(code)).join(', '),
                })
              : t('ocr.none')
          }
        >
          <Button
            onClick={() => void openExternal('ms-settings:regionlanguage').catch(() => undefined)}
          >
            {t('ocr.add')}
          </Button>
        </Row>
      </Group>

      <Group title={t('group.capture')}>
        <HotkeyField current={settings.hotkey} onChanged={(hotkey) => patch({ hotkey })} />
        <Row label={t('field.display')}>
          <select
            value={settings.resultDisplayMode}
            onChange={(e) =>
              patch({ resultDisplayMode: e.target.value as Settings['resultDisplayMode'] })
            }
            className={controlClass}
          >
            <option value="both">{t('display.both')}</option>
            <option value="overlay">{t('display.overlay')}</option>
            <option value="panel">{t('display.panel')}</option>
          </select>
        </Row>
      </Group>

      <Group title={t('group.translation')}>
        <Row label={t('field.service')}>
          <select
            value={settings.provider}
            onChange={(e) => patch({ provider: e.target.value as ProviderId })}
            className={controlClass}
          >
            <option value="mymemory">{t('provider.mymemory')}</option>
            <option value="deepl">{t('provider.deepl')}</option>
            <option value="google">{t('provider.google')}</option>
            <option value="libretranslate">{t('provider.libretranslate')}</option>
            <option value="llm">{t('provider.llm')}</option>
          </select>
        </Row>
        <ProviderFields settings={settings} patch={patch} />
      </Group>

      <Group title={t('group.appearance')}>
        <Row label={t('field.textSize')} hint={t('hint.textSize')}>
          <select
            value={settings.textScale}
            onChange={(e) => patch({ textScale: Number(e.target.value) })}
            className={controlClass}
          >
            {TEXT_SCALES.map((pct) => (
              <option key={pct} value={pct}>
                {pct === 100 ? t('textSize.normal', { pct }) : t('textSize.option', { pct })}
              </option>
            ))}
          </select>
        </Row>
        <Row label={t('field.uiLanguage')}>
          <select
            value={settings.uiLanguage}
            onChange={(e) => patch({ uiLanguage: e.target.value as Settings['uiLanguage'] })}
            className={controlClass}
          >
            <option value="system">{t('uiLanguage.system')}</option>
            {/* Each language in its own name: someone who can't read the
                current one must still find theirs. */}
            <option value="en">English</option>
            <option value="tr">Türkçe</option>
          </select>
        </Row>
        <Row as="div" label={t('field.theme')}>
          <Segmented
            label={t('field.theme')}
            value={settings.theme}
            onChange={(theme) => patch({ theme })}
            options={[
              { value: 'system', label: t('theme.system') },
              { value: 'light', label: `☀ ${t('theme.light')}` },
              { value: 'dark', label: `☾ ${t('theme.dark')}` },
            ]}
          />
        </Row>
      </Group>

      <Group title={t('group.general')}>
        <Row as="div" label={t('field.autostart')} hint={t('hint.autostart')}>
          <Switch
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
        </Row>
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
      className="flex flex-col gap-1 rounded-lg border border-amber-500/50 bg-amber-500/10 px-3 py-2.5 text-xs"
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
      <Row
        as="div"
        label={version ? t('about.version', { version }) : 'on-screen-translator'}
        hint={t('about.text')}
      >
        <Button onClick={() => void openExternal(REPO_URL).catch(() => undefined)}>
          {t('about.source')}
        </Button>
      </Row>
      <UpdateRow />
      <Row as="div" hint={t('about.tray')}>
        <Button tone="danger" onClick={() => void quitApp().catch(() => undefined)}>
          {t('about.quit')}
        </Button>
      </Row>
    </Group>
  );
}

type UpdateState =
  | { kind: 'idle' }
  | { kind: 'checking' }
  | { kind: 'upToDate'; current: string }
  | { kind: 'available'; version: string }
  | { kind: 'installing'; version: string }
  | { kind: 'failed'; error: AppError };

/**
 * Updates happen only from here, only when pressed (ADR-0010): the first press
 * asks GitHub whether there is a newer version; the second installs it. The
 * installer is signature-checked, closes the app, and starts it again.
 */
function UpdateRow() {
  const [state, setState] = useState<UpdateState>({ kind: 'idle' });

  const check = () => {
    setState({ kind: 'checking' });
    checkUpdate()
      .then((found) =>
        setState(
          found.version
            ? { kind: 'available', version: found.version }
            : { kind: 'upToDate', current: found.current },
        ),
      )
      .catch((thrown: unknown) => setState({ kind: 'failed', error: toAppError(thrown) }));
  };

  const install = (version: string) => {
    setState({ kind: 'installing', version });
    installUpdate().catch((thrown: unknown) =>
      setState({ kind: 'failed', error: toAppError(thrown) }),
    );
  };

  const hint = (() => {
    switch (state.kind) {
      case 'idle':
        return t('update.hint');
      case 'checking':
        return t('update.checking');
      case 'upToDate':
        return (
          <span className="text-emerald-600 dark:text-emerald-400">
            {t('update.upToDate', { version: state.current })}
          </span>
        );
      case 'available':
        return (
          <span className="font-medium text-sky-700 dark:text-sky-400">
            {t('update.available', { version: state.version })}
          </span>
        );
      case 'installing':
        return t('update.installing', { version: state.version });
      case 'failed': {
        // The way out when the button can't help: the releases page.
        const { message, actionUrl } = state.error;
        return (
          <>
            <span className="text-amber-600 dark:text-amber-400">{message} </span>
            {actionUrl ? (
              <InlineAction onClick={() => void openExternal(actionUrl).catch(() => undefined)}>
                {t('update.manual')}
              </InlineAction>
            ) : null}
          </>
        );
      }
    }
  })();

  return (
    <Row as="div" label={t('update.label')} hint={hint}>
      {state.kind === 'available' ? (
        <Button tone="primary" onClick={() => install(state.version)}>
          {t('update.install')}
        </Button>
      ) : (
        <Button disabled={state.kind === 'checking' || state.kind === 'installing'} onClick={check}>
          {t('update.check')}
        </Button>
      )}
    </Row>
  );
}

/*
 * One look for every control: the same height, the same width, the same
 * border. A row is a label (and an optional one-line hint) on the left and its
 * control on the right — the layout Windows' own Settings uses, so nothing
 * here has to be learned.
 */
const controlClass =
  'h-8 w-64 rounded-md border border-black/15 bg-white px-2 text-sm outline-none transition-colors ' +
  'focus:border-sky-500 focus:ring-2 focus:ring-sky-500/25 ' +
  'dark:border-white/15 dark:bg-zinc-800 dark:focus:border-sky-400';

function Button({
  children,
  onClick,
  disabled,
  tone = 'normal',
}: {
  children: React.ReactNode;
  onClick: () => void;
  disabled?: boolean;
  tone?: 'normal' | 'danger' | 'primary';
}) {
  const colors =
    tone === 'danger'
      ? 'border-red-500/40 text-red-600 hover:bg-red-500/10 dark:text-red-400'
      : tone === 'primary'
        ? 'border-sky-600 bg-sky-600 text-white hover:bg-sky-500'
        : 'border-black/15 bg-white hover:bg-black/[0.04] dark:border-white/15 dark:bg-zinc-800 dark:hover:bg-zinc-700';
  return (
    <button
      type="button"
      onClick={onClick}
      disabled={disabled}
      className={`inline-flex h-8 w-40 items-center justify-center whitespace-nowrap rounded-md border px-3 text-sm transition-colors disabled:opacity-50 ${colors}`}
    >
      {children}
    </button>
  );
}

/** A few mutually exclusive choices, all visible at once — the theme. */
function Segmented<T extends string>({
  label,
  value,
  options,
  onChange,
}: {
  label: string;
  value: T;
  options: { value: T; label: string }[];
  onChange: (value: T) => void;
}) {
  return (
    <div
      role="radiogroup"
      aria-label={label}
      className="flex h-8 w-64 rounded-md border border-black/15 bg-black/[0.04] p-0.5 dark:border-white/15 dark:bg-white/[0.06]"
    >
      {options.map((option) => {
        const selected = option.value === value;
        return (
          <button
            key={option.value}
            type="button"
            role="radio"
            aria-checked={selected}
            onClick={() => onChange(option.value)}
            className={`flex-1 truncate rounded px-1.5 text-xs transition-colors ${
              selected
                ? 'bg-white font-medium shadow-sm dark:bg-zinc-600'
                : 'opacity-70 hover:opacity-100'
            }`}
          >
            {option.label}
          </button>
        );
      })}
    </div>
  );
}

/** A real switch, not a 13-px checkbox at the far edge of the window. */
function Switch({
  label,
  checked,
  onChange,
}: {
  label: string;
  checked: boolean;
  onChange: (checked: boolean) => void;
}) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      onClick={() => onChange(!checked)}
      className={`relative h-6 w-11 shrink-0 rounded-full transition-colors ${
        checked ? 'bg-sky-600' : 'bg-black/20 dark:bg-white/20'
      }`}
    >
      <span
        className={`absolute left-1 top-1 h-4 w-4 rounded-full bg-white shadow transition-transform ${
          checked ? 'translate-x-5' : ''
        }`}
      />
    </button>
  );
}

/** The whole manual, where a first-time user will see it. */
function HowTo({ hotkey }: { hotkey: string }) {
  return (
    <section className="rounded-lg border border-sky-500/25 bg-sky-500/10 px-4 py-3 text-xs leading-relaxed">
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
    <section className="flex flex-col gap-1.5">
      <h2 className="px-1 text-xs font-semibold uppercase tracking-wide opacity-55">{title}</h2>
      <div className="divide-y divide-black/[0.07] rounded-lg border border-black/10 bg-black/[0.015] dark:divide-white/[0.07] dark:border-white/10 dark:bg-white/[0.03]">
        {children}
      </div>
    </section>
  );
}

/**
 * A `<label>` by default, so clicking the text focuses the control; `div` for
 * rows whose control is a button or a switch.
 */
function Row({
  label,
  hint,
  children,
  as = 'label',
}: {
  label?: string;
  hint?: React.ReactNode;
  children: React.ReactNode;
  as?: 'label' | 'div';
}) {
  const Tag = as;
  return (
    <Tag className="flex min-h-12 items-center justify-between gap-4 px-3.5 py-2">
      <span className="flex min-w-0 flex-1 flex-col">
        {label ? <span className="text-sm">{label}</span> : null}
        {hint ? (
          <span className={`text-xs leading-snug opacity-60 ${label ? 'mt-0.5' : ''}`}>{hint}</span>
        ) : null}
      </span>
      <span className="flex shrink-0 items-center gap-2">{children}</span>
    </Tag>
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
      className={controlClass}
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
      className={controlClass}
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
    <Row
      as="div"
      label={t('field.shortcut')}
      hint={
        message ? (
          <span className="text-amber-600 dark:text-amber-400">{message}</span>
        ) : (
          t('hint.shortcut')
        )
      }
    >
      <button
        type="button"
        aria-label={t('field.shortcut')}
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
        className={`${controlClass} text-left font-mono ${recording ? 'border-sky-500 ring-2 ring-sky-500/25' : ''}`}
      >
        {recording ? t('shortcut.recording') : current}
      </button>
    </Row>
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

  return (
    <>
      {provider === 'mymemory' ? (
        <Row label={t('field.email')} hint={t('mymemory.note')}>
          <TextField
            type="email"
            value={settings.mymemoryEmail}
            onCommit={(mymemoryEmail) => patch({ mymemoryEmail })}
            placeholder={t('mymemory.placeholder')}
          />
        </Row>
      ) : null}

      {provider === 'libretranslate' ? (
        <Row label={t('field.server')}>
          <TextField
            type="url"
            value={settings.libretranslateEndpoint}
            onCommit={(libretranslateEndpoint) => patch({ libretranslateEndpoint })}
            placeholder="https://libretranslate.com"
          />
        </Row>
      ) : null}

      {provider === 'llm' ? (
        <>
          <Row label={t('field.endpoint')}>
            <TextField
              type="url"
              value={settings.llmEndpoint}
              onCommit={(llmEndpoint) => patch({ llmEndpoint })}
              placeholder="https://api.openai.com/v1"
            />
          </Row>
          <Row label={t('field.model')}>
            <TextField
              value={settings.llmModel}
              onCommit={(llmModel) => patch({ llmModel })}
              placeholder={t('model.placeholder')}
            />
          </Row>
        </>
      ) : null}

      {provider !== 'mymemory' ? <ProviderKeyField provider={provider} /> : null}

      <TestRow provider={provider} />
    </>
  );
}

/** A link-styled button, for the small actions that live inside a hint. */
function InlineAction({ children, onClick }: { children: React.ReactNode; onClick: () => void }) {
  return (
    <button
      type="button"
      onClick={onClick}
      className="text-sky-700 underline underline-offset-2 hover:text-sky-600 dark:text-sky-400"
    >
      {children}
    </button>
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
  const keyPage = KEY_PAGES[provider];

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

  const remove = () =>
    setProviderKey(provider, '')
      .then(() => {
        setIsSet(false);
        setStatus(t('key.removed'));
      })
      .catch((thrown: unknown) => setStatus(toAppError(thrown).message));

  const optional = provider === 'libretranslate' || provider === 'llm';
  const hint = (
    <>
      {status ? <span>{status} </span> : null}
      {isSet ? (
        <InlineAction onClick={() => void remove()}>{t('key.remove')}</InlineAction>
      ) : keyPage ? (
        <InlineAction onClick={() => void openExternal(keyPage.url).catch(() => undefined)}>
          {t(keyPage.label)}
        </InlineAction>
      ) : null}
    </>
  );

  return (
    <Row as="div" label={optional ? t('key.labelOptional') : t('key.label')} hint={hint}>
      <input
        type="password"
        aria-label={optional ? t('key.labelOptional') : t('key.label')}
        value={draft}
        onChange={(e) => setDraft(e.target.value)}
        onBlur={save}
        onKeyDown={(e) => {
          if (e.key === 'Enter') e.currentTarget.blur();
        }}
        className={controlClass}
        placeholder={isSet ? t('key.placeholderSaved') : t('key.placeholder')}
        autoComplete="off"
      />
    </Row>
  );
}

/** FR-63: a real round trip with a fixed sample — never screen content. */
function TestRow({ provider }: { provider: ProviderId }) {
  const [state, setState] = useState<{ ok: boolean; message: string } | 'testing' | null>(null);
  useEffect(() => setState(null), [provider]);

  const hint =
    state === 'testing' ? (
      t('test.running')
    ) : state ? (
      <span
        className={
          state.ok ? 'text-emerald-600 dark:text-emerald-400' : 'text-amber-600 dark:text-amber-400'
        }
      >
        {state.message}
      </span>
    ) : (
      t('hint.connection')
    );

  return (
    <Row as="div" label={t('field.connection')} hint={hint}>
      <Button
        disabled={state === 'testing'}
        onClick={() => {
          setState('testing');
          testProvider(provider)
            .then(setState)
            .catch((thrown: unknown) =>
              setState({ ok: false, message: toAppError(thrown).message }),
            );
        }}
      >
        {t('test.button')}
      </Button>
    </Row>
  );
}
