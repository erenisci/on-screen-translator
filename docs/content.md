---
summary: "The words of the program in English and Turkish - one word for one thing, five rules of tone, and the three privacy sentences in their exact form. Open it before writing anything a person reads, README and release notes too."
updated: 2027-01-02
---

# Words

The texts stand in `src/lib/i18n.ts` (pages) and beside the code in `src-tauri/src/` as `t("English", "Türkçe")` (faults, tray, titles). This page says which words they use. Both languages are written on their own, neither is a translation of the other.

## One word for one thing

| Thing | English | Türkçe | Not |
| - | - | - | - |
| The program | on-screen-translator, "the app" | on-screen-translator, "uygulama" | tool, program |
| The keys that start it | shortcut | kısayol | hotkey, binding |
| What is drawn around the text | box | kutu | selection, region |
| What is to be read | text, text on the screen | yazı, ekrandaki yazı | metin, OCR |
| The large result on the picture | on the text | yazının üstünde | overlay |
| The small window | panel | panel | popup |
| The window | Settings | Ayarlar | preferences |
| Its places | General, Translation, About | Genel, Çeviri, Hakkında | |
| Who translates | service | servis | provider, API |
| The result, and what was read | translation, original | çeviri, orijinal | source, kaynak metin |
| Language of the result | Translate into | Çeviri dili | target |
| Language of the words in our windows | App language | Uygulama dili | interface, arayüz |
| A server of one's own | server address | sunucu adresi | endpoint, URL |
| The secret of a service | API key in labels, "key" in sentences | API anahtarı, "anahtar" | token |
| AI | AI model | yapay zekâ modeli, with â | LLM, yapay zeka |
| Where the icon is | beside the clock | saatin yanında | tray, sistem tepsisi |

Services by their own names: MyMemory, DeepL, LibreTranslate, Google Translate (Google Çeviri).

## Commands

The same words in menu, button, tip and help.

| English | Türkçe |
| - | - |
| Translate text on screen | Ekrandaki yazıyı çevir |
| Copy, Copied | Kopyala, Kopyalandı |
| Keep open | Açık tut |
| Show panel | Paneli göster |
| Try again | Yeniden dene |
| Open Settings | Ayarları aç |
| Open Windows language settings | Windows dil ayarlarını aç |
| Change shortcut | Kısayolu değiştir |
| Remove (a key), "Remove the key?" | Sil, "Anahtar silinsin mi?" |
| Test connection | Bağlantıyı test et |
| Check for updates, Update now | Güncellemeleri denetle, Şimdi güncelle |
| How to use | Nasıl kullanılır |
| Close (a window), Quit (the app) | Kapat, Çıkış |

Names of Windows, as Windows 11 writes them: Credential Manager, Kimlik Bilgileri Yöneticisi · Task Manager, Görev Yöneticisi · Startup apps, Başlangıç uygulamaları · Language & region, Dil ve bölge · Optical character recognition, Optik karakter tanıma (only in help).

## Tone, five rules

1. First what happened, then what helps. Two short sentences, and the button does the rest.
2. Words of somebody who plays a game. A technical word only where the person has to type or find exactly that.
3. Nobody is blamed and nobody is begged: no "invalid", no "please", no "oops". Turkish says *siz*; buttons are bare verbs.
4. Promise only what [security.md](security.md) proves. Say "nothing was sent" when it was not.
5. Whole sentences with `{placeholders}`, never glued from halves. A name in a Turkish sentence stands so that it needs no ending: "{name} ile bağlantı kurulamadı".

No exclamation marks. Three dots only for work that is going on. Numbers as the language writes them: 5,000 and 5.000, 100% and %100.

## The three privacy sentences

Word for word, in this order, in the app (`privacy.*`), README, release notes and stores. Whoever changes one changes all, and [security.md](security.md) first.

1. The picture of your screen never leaves this computer.
2. From your screen, only the text in your box is sent, and only to the translation service set in Settings.
3. No account, no ads, no tracking.

1. Ekran görüntüsü bu bilgisayardan hiç çıkmaz.
2. Ekranınızdan yalnızca çizdiğiniz kutudaki yazı gönderilir, o da yalnızca Ayarlar'da seçili çeviri servisine.
3. Hesap yok, reklam yok, takip yok.
