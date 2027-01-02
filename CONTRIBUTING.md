# Contributing

One person looks after this project in their free time. Small, tested changes are the easiest to take in.

## What helps most

- **Trying it where nobody has yet**: scaling of 175% and more, remote desktop, locking Windows while the screen is frozen, games in exclusive full screen. Tell what happened in an [issue](https://github.com/erenisci/on-screen-translator/issues/new/choose), also if it simply worked. The full list: [docs/testing.md](docs/testing.md#what-never-was).
- **Repairs**, best with a test that fails without them. What looks like a fault and is a cost taken on purpose stands in [docs/limits.md](docs/limits.md).
- **Better words** in the English or Turkish interface. [docs/content.md](docs/content.md) says which word is used for which thing.

For anything larger, such as a new service or a new setting, open an issue first. It saves you work that does not fit.

**Not wanted**: accounts, sync, a server, telemetry, ads, an automatic update check, a general screenshot tool. Why: [docs/product.md](docs/product.md#later-and-never).

## Set-up

You need Windows 10 (1809) or newer, Node.js 20.19 or newer, Rust stable with the MSVC toolchain, and the Visual Studio Build Tools with "Desktop development with C++".

```bash
git clone https://github.com/erenisci/on-screen-translator
cd on-screen-translator
npm ci
npm run tauri dev
```

Settings opens, and the icon waits beside the clock. Quit an installed copy first: only one can run at a time, and a second start opens the Settings of the first. How the parts fit together: [docs/architecture.md](docs/architecture.md).

## Checks

The same ones run on GitHub for every pull request:

```bash
npm run format:check
npm run lint
npm run typecheck
npm test
cd src-tauri
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

`cargo test` also writes `src/lib/types.gen.ts`. If a Rust type changed, commit that file too. The tests that read text skip themselves when Windows has no language for it.

**Anything that touches the picture, coordinates or windows must be tried on two monitors with different scaling.** The machine on GitHub has one screen at 100% and cannot see these faults.

## Rules that must not be broken

1. Inside the core every coordinate is a physical pixel of the whole desktop. Only `src/lib/coords.ts` converts.
2. Nothing runs while the app waits: no timer, no watcher, no window.
3. The screen is captured once. Every box is cut out of that picture.
4. One request per capture, never one per line. Only a limit of the service allows more.
5. The picture never leaves the computer. Nothing captured is written to disk or to a log.
6. No request that the person did not start.
7. Keys live only in Windows Credential Manager, and only `secrets.rs` touches them.
8. The windows only draw: no network, no files. They reach the core through `src/lib/ipc.ts`.
9. If translating fails, the text that was read stays.

The reasons stand in [docs/decisions/](docs/decisions/). A new dependency needs a reason too.

## Pull requests

Work in a branch of your own fork and keep one pull request to one thing. Commit messages follow [Conventional Commits](https://www.conventionalcommits.org/), for example `fix(capture): keep the box on the second screen`. Say what you tried and on which screens. If the behaviour changed, change its document in `docs/` with it.

Your contribution is published under the [MIT license](LICENSE) of this project. Security holes do not belong here: [SECURITY.md](SECURITY.md).
