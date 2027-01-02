# Security

This app listens for a shortcut, takes a picture of the screen and sends text to a translation service. If you find a way in which it breaks one of [its promises](docs/security.md#promises), that is worth a report.

## Reporting a hole

Report it in private, not in a public issue: [Report a vulnerability](https://github.com/erenisci/on-screen-translator/security/advisories/new), also under *Security* at the top of this repository. You need a GitHub account.

What helps:

- the version of the app (Settings, About) and of Windows
- the steps, and what somebody could gain by it
- an example with invented text. Leave out real keys and anything private from your screen

Most important are: a picture or text from the screen that reaches the disk, a log or somebody who was not chosen; a key that goes anywhere but to its own service; an update that is installed without a valid signature; code that runs because of a text on the screen or an answer from a service.

Not a hole: the warning of Windows at the first start. The installers are not code-signed, and the [README](README.md#install) says so.

## Which version

Repairs go into the newest release only. Settings, About, *Check for updates* brings it.
