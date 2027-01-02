---
summary: "How a version reaches people: CI checks, the release build, signing key, publishing, testing an update locally, and what to do when a release is bad."
updated: 2027-01-02
---

# Release and delivery

GitHub Releases is the only channel. **People only ever get files that CI built from a tag**, never a file from a developer's computer: in a program like this, trust in the file is everything.

Released so far: 0.1.0, 0.2.0, 0.2.1, 1.0.0, 1.0.1, 1.0.2, 1.1.0.

## CI

**`check.yml`**, on every push and pull request, on Windows because reading works nowhere else: format, ESLint, types, tests, `cargo fmt`, clippy, `cargo test`, and whether `types.gen.ts` is fresh. `npm audit` only warns.

**`release.yml`**, on a tag `v*`:

1. The tag must equal the version in `tauri.conf.json`, `package.json` and `Cargo.toml`, and `CHANGELOG.md` must have a section for it.
2. Three jobs, each on its own machine. `build`: all checks again, then the program, without any secret. `sign`: makes installers and signatures from it; it compiles nothing, and only its one step sees the key. `publish`: the only one that may write to the repository; it runs no code from it.
3. A **draft** release with:

| File | For |
| - | - |
| `on-screen-translator_<version>_x64-setup.exe` | The normal download (NSIS). Per user, no administrator |
| `on-screen-translator_<version>_x64_en-US.msi` | Per computer, needs administrator |
| `on-screen-translator_<version>_x64-portable.exe` | Runs without installing; needs the WebView2 runtime. Settings still lie in `%APPDATA%` |
| `latest.json` | What the update button reads |
| `THIRD-PARTY-LICENSES.txt` | Licences of the libraries inside; the installers bring it along |
| `SHA256SUMS.txt` | Checksums |

What the separation does not do: a package, crate or compiler that was taken over can still change the program in `build`, and `sign` signs what it is given. It keeps the key from being stolen.

**Actions are named by commit**, with the version behind it, because a tag can be moved to other code. To renew one, look up the commit of the new version, read what changed, and replace both: `gh api repos/actions/checkout/commits/v4.4.0 --jq .sha`.

A rule on GitHub protects the tags `v*`: they start a release.

The draft is deliberate. CI can prove that it builds, not that it installs and translates on a strange computer. Installed programs see a new version only once the draft is published.

## Signing

- **Updates are signed** with a minisign key. Only the job `sign` reads it, from the secrets `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. The only other copy is kept offline by the maintainer. The public half stands in `tauri.conf.json`. If the key is lost or leaks: [security.md](security.md#updates). The job runs in the environment `release`, which only tags `v*` may use. That protects the two secrets only once they are stored there and deleted from the repository; until then every workflow on a branch of this repository could read them.
- **The program itself is not code-signed**, so SmartScreen warns (TD-03).
- A local build with installers needs the two variables as well. Without them: `npx tauri build --no-bundle`, or `npx tauri build --config '{"bundle":{"createUpdaterArtifacts":false}}'`.

## The installer

Tauri's own NSIS template, changed only through its settings; files in `src-tauri/windows/`.

- `installer.nsh`: tells Windows that icons have changed, and deletes `%APPDATA%\on-screen-translator` if the box in the uninstaller is ticked.
- `English.nsh`, `Turkish.nsh`: all texts. `English.nsh` also holds two small functions: an older version is there, so *Update* is chosen and not *Remove first*; *Remove* ends the setup instead of installing again.
- After an update of the Tauri CLI, open the installer three times by hand: with the same version there (repair, then remove), and with an older one. The functions use names of the template.

## Release

1. Raise the version in the three files and `Cargo.lock`. `tauri.conf.json` is the one that counts.
2. Turn `[Unreleased]` in `CHANGELOG.md` into the version with its date, in words for users.
3. If a package changed: `npm run licenses`, which needs `cargo-about`, writes `THIRD-PARTY-LICENSES.txt` anew. Look for known holes with `npm audit` and `cargo audit`.
4. Run the live test and the hand checks in [testing.md](testing.md#by-hand).
5. Commit, tag `v<version>` on `main`, push the tag.
6. Download the draft's files, compare the checksums, install, translate something, update from the previous version.
7. Publish. Only then does the update button find it.

If the run for a tag fails, leave the tag, repair it and release the next patch number. Tags are protected, and one that moved could mean two different programs.

Versions: **major** for a removed feature or a change people must notice, **minor** for a new feature, **patch** for repairs. Release when something is finished, not by date; a fault that hurts a user goes out at once.

## Trying an update without publishing

Build an "old" version whose updater points to this computer:
`--config '{"plugins":{"updater":{"dangerousInsecureTransportProtocol":true,"endpoints":["http://127.0.0.1:8765/latest.json"]}}}'`
and a "new" one with `--config '{"version":"X.Y.Z"}'`. Serve the new installer and a hand-written `latest.json` from that port. Never commit these settings.

## When a release is bad

It cannot be taken back from a computer. What was installed stays until the person acts.

- **Withdraw it at once** if settings are lost, the program does not start, the shortcut never works, or captured text reaches the disk. For a smaller fault, publish a repaired version soon.
- Withdraw means: mark it as a pre-release, so that `releases/latest` and with it the update button point to the version before. Write into its notes what is wrong and what to do. Never delete or move the tag, and keep old versions downloadable.
- Then repair and release a higher number. That reaches people as fast as going back does.
- A person who wants the older version should uninstall first: `tauri.conf.json` has `allowDowngrades: false`. Settings and keys survive this.
- The older version must be able to read the newer settings file. Unknown keys are kept for this reason, but there is no backup copy before a migration, so try the way back before a release that raises `schemaVersion`.

## Left out on purpose

App store, winget, Chocolatey, MSIX: each is one more description to keep right, so only when users ask. Automatic version numbers, generated changelogs and dependency robots: more noise than use for one maintainer (TD-08).
