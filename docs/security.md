---
summary: The privacy promises and what keeps each one true - what data exists and where it goes, keys, network, what may never be logged, the updater, dependencies.
updated: 2027-01-02
---

# Security and privacy

This program listens for a key, captures the screen and talks to the internet. That is also a description of malware. So every promise must be something a reader can check in the code, and not a statement of policy.

## Promises

They are published. Whoever weakens one needs a decision and a change of the README, not only a code review.

| No. | Promise | Kept by |
| - | - | - |
| G1 | The picture never leaves the computer | Reading is done by Windows on the device; no code sends picture bytes |
| G2 | Only the text that was read is sent, to the chosen service, when the person starts it | `translate/` is the only module that sends text |
| G3 | No telemetry, crash reports or automatic update check | No such dependency; the updater runs only from its button |
| G4 | Keys live only in Windows Credential Manager | `secrets.rs` is the only module that touches them |
| G5 | Nothing captured is written to disk | No file access in capture or pipeline |
| G6 | No administrator rights to run | Settings per user, autostart under `HKCU`. The NSIS installer needs none either; the MSI does |
| G7 | The webviews have no network, files or system access | `capabilities/`: listening to events, and for the panel being dragged, nothing else. The content policy in `tauri.conf.json`. `is_own_page` in `windows_mgr.rs`: a window shows no foreign page |

## Data

| What | Where | How long | Leaves the computer |
| - | - | - | - |
| Frozen picture | memory | until the overlay closes | never |
| Text and translation | memory | until overlay and panel are closed. `Esc` during a translation stops what has not been sent yet and drops the answer | the text only, to the chosen service |
| Settings, with the optional MyMemory email | `%APPDATA%\on-screen-translator\settings.json` | until deleted | the email only to MyMemory |
| Keys | Credential Manager, `on-screen-translator:<service>`, with the address they belong to | until deleted | only to their service, at that address |
| Logs | `%APPDATA%\on-screen-translator\logs` | 7 files, one per day | never |

Uninstalling removes the program and the autostart entry. Settings and logs stay, so that a new installation finds them, unless the box in the uninstaller is ticked (since 1.1.0). Keys always stay: delete their entries in Credential Manager.

## Keys

- Each service has its own entry, so changing the service and back costs no retyping.
- The webview can set, test and delete a key and ask whether there is one. It can never read one.
- LibreTranslate and the AI model have an address of the person's own. Their key belongs to the scheme, host and port it was entered for and is sent nowhere else ([decision 0011](decisions/0011-addresses-and-their-keys.md)). `translate::build_provider` compares; there is no other way from a stored key to a request.
- A key never stands in an environment variable either, not even for development: child processes and crash dumps would see it.

## Network

There are two ways out, both only when the person acts:

1. `src-tauri/src/translate/http.rs`: the text, to the service.
2. `src-tauri/src/updater.rs`: one fixed address at GitHub, from the button in Settings.

Any third way needs a decision. Further rules:

- TLS always, through Windows' own library. Plain HTTP is allowed only to this computer and to private number addresses, for a model or server of one's own (`translate/address.rs`, [decision 0011](decisions/0011-addresses-and-their-keys.md)). An address that is refused is never replaced by another one: nothing is sent.
- Requests to those addresses do not pass a proxy. Redirects are not followed, to nobody.
- A request holds the text, the languages, the key if there is one, and the program's name and version as user agent. No identifier of the computer.
- MyMemory takes the text in the address. So no address is ever logged: `HttpRequest` prints only method and host, and network errors only their kind. Both are tested.
- Links open only from a list of addresses, compared as whole beginnings: `https://www.deepl.com.evil.example` does not pass.
- The picture protocol gives out two pictures from memory, only for the running session.

## Logs

**Captured text, translations and pictures are never logged, at any level, and there is no switch for it.** Libraries may write only warnings and errors, whatever `RUST_LOG` says (`logging.rs`), because the HTTP client describes whole addresses and headers below that. A panic leaves its place in the code and not its message. Both are tested in `tests/log_privacy.rs`. A log lies on the disk for a long time and is attached to bug reports. Also never: keys, answers of a service, the clipboard, titles of other windows, paths outside the program's own folder.

What is logged is the shape: counts, sizes, times, languages, codes.

| Line | Tells |
| - | - |
| `started` | version, `dpi_awareness` (must be `per_monitor_v2`), whether the shortcut works |
| `capture_started` | monitors, scale factors, bounds, time of the capture |
| `crop_complete` | wanted and real selection, preparation steps, text height |
| `ocr_complete` | language, lines, paragraphs, characters, time |
| `translate_complete` | service, languages, whether the paragraphs matched, error code, times. Ask for this one first when somebody reports a fault |
| `frame_blank_retrying`, `update_…`, `hotkey_…`, `panic` | as named |

Logs are JSON, one file per day (`otr.<date>.log`). `RUST_LOG=otr_lib=debug` shows more, `OTR_DEV_LOG_DIR` moves the folder; both are for development. That nothing captured is logged rests on care and on the check in [testing.md](testing.md#by-hand).

## Updates

The updater is the one path that runs code from the internet.

- The installer's minisign signature is checked against the public key in `tauri.conf.json` before it runs. Without a valid one it does not run.
- The private key exists in two places: the secrets of GitHub Actions and one offline copy of the maintainer. It is never in the repository, a log or a script.
- In CI only one step sees it, on a machine where nothing is compiled and no package runs a script ([deploy.md](deploy.md#ci)). A rule on GitHub protects the tags `v*` that start that run.
- From 1.1 on, the signature must also name the version it was made for (`requireSignedVersion`), so that an old installer cannot pass as a new one.
- If it leaks: make a new pair at once and publish a version with the new public key, which people must install by hand. If it is lost, the same.
- Only published releases are found, never drafts.

## Dependencies

A bought or broken dependency is the likeliest way to attack this program. Few and known ones; each needs a reason and must not use the network by itself. Lock files are committed and hold the exact versions. Actions in the workflows are named by commit. CI runs `npm audit` and only warns, because an old weakness in a distant package must not stop a repair. Nothing checks the Rust crates.

## Reporting a weakness

In private, not through a public issue: on GitHub under *Security*, *Report a vulnerability*.
