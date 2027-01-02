<div align="center">

<img src="app-icon.svg" width="88" alt="" />

<h1>on-screen-translator</h1>

**A free screen translator for Windows: press a shortcut, drag a box around text you cannot read, and read it in your language in the same place.**

Made for text you cannot select: games, PDFs, videos, error messages, installers.

**[Download for Windows](https://github.com/erenisci/on-screen-translator/releases/latest)** · [Türkçe](README.tr.md)

<img src="docs/assets/result.png" width="820" alt="The quest screen of a German game: in the yellow box, title and text stand in English in the same place" />

</div>

## Install

1. Open the [latest release](https://github.com/erenisci/on-screen-translator/releases/latest) and download the file that ends in **`_x64-setup.exe`**. It is about 3 MB.
2. Start it. It needs no administrator rights.
3. Windows will probably say **"Windows protected your PC"**. Press **More info**, then **Run anyway**.
4. The app opens with a sentence to try it on.

You need Windows 10 (version 1809 or newer) or Windows 11, 64-bit. No account and no key. The other files on that page: the `.msi` installs for everybody on the computer and needs an administrator, the `portable.exe` runs without installing.

**Why the warning?** The app has no paid code signature, so Windows does not know who made it. You do not have to trust a stranger: the code is open, GitHub builds the installers [from this code](.github/workflows/release.yml), and the checksums lie beside the download. If *Smart App Control* is on in Windows 11, it can block the app completely, and [Windows allows no exception for a single app](https://support.microsoft.com/topic/285ea03d-fa88-4d56-882e-6698afdb7003).

## Use

1. Press **Alt+Shift+T**. The screen stands still.
2. Drag a box around the text.
3. Read. Drag again for more.
4. Press **Esc**, and you are back where you were.

<div align="center">
<img src="docs/assets/manual.png" width="820" alt="A page of a German vacuum cleaner manual: the paragraph about the flashing red light stands in English in the same place" />
</div>

Good to know: **Enter** reads the same area again, for the next line of a game or film. **Ctrl+C** copies the translation, **+** and **−** change the text size. Between two translations the app waits beside the clock. Click its icon instead of pressing the shortcut, or right-click it for Settings and Quit.

## What it does

- Puts the translation **on the original text**, in a small panel beside it, or both.
- Keeps the **original** in the panel, to copy or to translate into another language.
- **Finds out the language** of the text by itself and offers 51 languages to translate into.
- Works across **several screens**, also when they are scaled differently.
- Stays **out of the way**: nothing runs while it waits. In our measurement it then used 17.8 MB of memory and no processor time.
- Speaks **English and Turkish**, light and dark, with text up to 200%.

| The panel | Settings |
| - | - |
| <img src="docs/assets/panel.png" width="380" alt="The panel with the English translation of a German subtitle above, the original below, and a Copy button for each" /> | <img src="docs/assets/settings.png" width="420" alt="Settings, General: language, shortcut, place of the translation, text size, theme" /> |

## Who translates

The app itself is free. You can start at once with MyMemory and change the service in Settings.

| Service | What it costs | What you need |
| - | - | - |
| **MyMemory** (set at first) | Free: about 5,000 characters a day, 50,000 if you enter an email | Nothing |
| **DeepL** | [Free and paid plans](https://www.deepl.com/pro-api) | Your own key |
| **Google Translate** | [Paid by use, with a free monthly amount](https://cloud.google.com/translate/pricing) | Your own key |
| **LibreTranslate** | Free on your own server | Its address |
| **AI model** | Free on your own computer, for example with Ollama. Otherwise the price of whoever runs it | Address and model, often a key. Any OpenAI-compatible server works |

## Privacy

1. The picture of your screen never leaves this computer.
2. From your screen, only the text in your box is sent, and only to the translation service set in Settings.
3. No account, no ads, no tracking.

The text is read on your computer, by the text recognition (OCR) of Windows. To be translated it goes over the internet to the service, so leave out passwords. With an AI model or LibreTranslate on your own computer it stays there. Keys are kept in Windows Credential Manager, and the app looks for updates only when you press the button. How each promise is kept: [docs/security.md](docs/security.md).

## Questions

**Where is the app?** Beside the clock. Windows often hides new icons: click **^** there.

**The shortcut does nothing.** Windows holds it back while a window with administrator rights is in front: click the icon beside the clock instead. If another app uses the same keys, choose others in Settings.

**Does it work in games?** In windowed and borderless mode. A game in exclusive full screen, or a protected video, can refuse the picture or give a black one.

**Does it translate live?** No. It translates when you ask it to, one box at a time.

**Which languages can it read?** Those your Windows can read. For others: Settings, Translation, *Add a language*, and install *Optical character recognition* with it.

**It reads something wrong.** Very small text (about 8 pixels high), decorated letters, handwriting and vertical text are its weak points.

**Does it work offline?** Reading does, translating needs the service. If it cannot be reached, the original stays and can be copied.

**My antivirus complains.** A shortcut that works everywhere and a picture of the screen look suspicious to a scanner. Every release is listed with its checksums, and the code is here to read.

**How do I update or remove it?** Update: Settings, About, *Check for updates*. Remove: in Windows Settings under Apps, like any other. Settings and logs in `%APPDATA%\on-screen-translator` stay, unless you tick the box for them. Keys stay in Credential Manager until you delete them. If something is broken, start the same installer again and choose *Repair*.

**Something else is wrong?** [Open an issue](https://github.com/erenisci/on-screen-translator/issues/new/choose). A security hole is better [reported in private](SECURITY.md).

## Build it yourself

With Node.js 20.19 or newer, Rust (MSVC) and the Visual Studio Build Tools ("Desktop development with C++"):

```bash
git clone https://github.com/erenisci/on-screen-translator
cd on-screen-translator
npm ci
npm run tauri dev
```

Settings opens, and the icon waits beside the clock. The core is Rust with Tauri 2, the windows are React. Start with [CONTRIBUTING.md](CONTRIBUTING.md), then [how it is built](docs/architecture.md), [known limits](docs/limits.md) and [all documents](docs/index.md). What changed: [CHANGELOG.md](CHANGELOG.md).

## License

[MIT](LICENSE), by Eren İşci. Parts of others: [icons](THIRD-PARTY-NOTICES.md), [libraries](THIRD-PARTY-LICENSES.txt).
