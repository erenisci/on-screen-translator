---
title: "ADR 0010: Updates on request — a button in Settings, signed installers, no automatic check"
discipline: code
status: Accepted
date: 2026-12-13
---

# ADR 0010: Updates on request — a button in Settings, signed installers, no automatic check

## Status

Accepted — 2026-12-13. Brings FR-96 (auto-update, deferred) forward in a narrower form. Amends guarantee G3 in
[security.md](../../operations/security.md) and invariant 6 in `CLAUDE.md`.

## Context

Users had no way to learn that a new version exists, and updating meant finding the GitHub page, downloading an
installer and running it — a real barrier for the non-technical people this tool is for. The maintainer asked for
"a button in Settings that updates the app".

What stood in the way was a published promise: **no update ping** (G3) and **one egress point** — all network code in
`translate/`. A background update check is exactly the phone-home the project rules out, and it would also break
"nothing runs while idle" (invariant 2).

## Decision

1. **A button, never a check by itself.** Settings → About → *Check for updates*. Pressing it makes one HTTPS request
   for `https://github.com/erenisci/on-screen-translator/releases/latest/download/latest.json`. There is no check at
   startup, no timer, no "remind me later". If the user never presses it, the app never contacts GitHub.
2. **Two steps.** The check only reports ("Version 1.0.3 is available"). Downloading and installing needs a second
   press, *Update now*. The update installed is exactly the one shown.
3. **Signed installers.** `tauri-plugin-updater` verifies a minisign signature over the downloaded installer against
   the public key compiled into the app (`plugins.updater.pubkey` in `tauri.conf.json`). The private key and its
   password are GitHub Actions secrets (`TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`); the
   maintainer keeps the only other copy offline. An installer that doesn't verify is not run.
4. **Runs in the core.** The webview calls `check_update` / `install_update` through `ipc.ts` like everything else; it
   gets no updater permission of its own (invariant 8). The NSIS installer runs in passive mode: a progress bar, no
   questions; it closes the app, installs over it and starts it again. Settings and keys are untouched.
5. **Published releases only.** `latest.json` is produced by `release.yml` and reached through `releases/latest`, which
   never resolves to a draft — so a build reaches users only after the maintainer has installed and checked it, as
   before.

## Alternatives considered

- **Check at startup, or daily.** The usual design. Rejected: an outbound request the user didn't initiate (G3), and a
  background task (invariant 2).
- **Open the releases page in the browser.** No new network code at all. Rejected as the only option: it leaves
  downloading and running an installer to someone who asked for a button precisely to avoid that. The error message
  still links there as a fallback.
- **Our own download-and-run code** with the SHA256 from `SHA256SUMS.txt`. Rejected: a checksum from the same release
  proves only that the download wasn't corrupted, not who made it; and the plugin already handles the NSIS update
  flags, passive install and restart.

## Consequences

- **A second egress point.** Network code now lives in `translate/` *and* in the updater plugin, reached only from
  `updater.rs`. It sends no captured content — only a request for a fixed URL; GitHub sees the IP and user agent of
  someone who pressed the button.
- **The key is a single point of failure.** If it's lost, installed copies can't be updated by the button again — only
  by a manual install of a build with a new key. If it leaks, an attacker who can also publish a release on this repo
  could ship a signed malicious update. It lives in two places: the repo's Actions secrets and the maintainer's
  offline copy.
- **Local `npx tauri build` needs the key** to produce installers (`createUpdaterArtifacts`). Without it, build with
  `--no-bundle`, or `--config '{"bundle":{"createUpdaterArtifacts":false}}'` ([deployment.md](../../operations/deployment.md)).
- **Portable users** get the NSIS installer when they update — the portable exe has no installer of its own to update.
- **Versions before 1.0.2 have no button.** Users on them update by hand once.
