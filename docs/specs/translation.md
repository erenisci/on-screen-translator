---
summary: "Translation: the five services and their limits, packing into requests, matching answers to paragraphs, language codes, how failures are told apart."
status: built
updated: 2027-01-02
---

# Translation

Feature F6. Why several services and the person's own key: [decision 0003](../decisions/0003-translation-provider-abstraction.md). Why MyMemory and whole paragraphs: [decision 0006](../decisions/0006-mymemory-keyless-default-and-block-batching.md).

## What it is for

It turns paragraphs into the target language, fast, with context, and without a key on the first day.

## How it behaves

- The unit is the **paragraph**, never the line: a sentence over three lines would become three fragments.
- Paragraphs are packed in order into as few requests as the service allows (`translate/batch.rs`). One that is too long alone is cut at sentences, then at words, and joined again afterwards.
- A different number of answers than paragraphs is never guessed at: nothing is drawn in place, the panel shows all of it (TD-06).
- Text known to be in the target language is not sent. If the service says so, or answers with the same text, it counts as the same.
- **Nothing is repeated automatically.** A failed request is shown, and the person decides.
- A request ends after 30 seconds, connecting after 6. `HTTP_PROXY` and `HTTPS_PROXY` are respected, for company networks, but not for this computer and private number addresses. Redirects are not followed.
- **`Esc` ends it.** Before every request the program asks whether the capture is still open, so what has not been sent stays here. A request that is under way cannot be called back; its answer is dropped, neither stored nor shown. Closing the panel does the same to a translation into another language.
- "Test connection" makes a real request with a fixed sentence.

## The services

| Service | Key | Characters per request | Paragraphs per request | To know |
| - | - | - | - | - |
| MyMemory (default) | none | 480 | 50 | See below |
| DeepL | needed | 30,000 | 50 | A key ending in `:fx` is a free one and goes to a different host |
| Google (v2) | needed | 5,000 | 128 | The key goes in a header, not in the address. A wrong key is answered with 400, not 401 |
| LibreTranslate | optional | 5,000 | 100 | Meant for a server of one's own, also without TLS in the home network. An empty address means the public one, which refuses requests without a key |
| OpenAI-compatible | optional | 6,000 | 60 | For OpenAI, a gateway, or a local Ollama or LM Studio. Needs address and model. Asked for a JSON list; code fences and a preamble are tolerated, a wrong count is not |

**MyMemory, measured on 2026-12-08:**

- More than 500 characters are refused. The program packs to 480, which leaves room for the line breaks.
- It takes one text per request, so paragraphs are joined with line breaks, which it keeps.
- About 5,000 characters a day per address, 50,000 if a contact email is given. The email goes to MyMemory only.
- Errors come as HTTP 200 with the message in place of the translation, and the inner status is sometimes a number, sometimes a text. So the inner status is what counts.
- It is a GET request, so the text stands in the address. Therefore no address is ever logged.

**Address and key** of LibreTranslate and the AI model: which addresses are allowed, and that a key goes only to the one it was entered for, stands in [decision 0011](../decisions/0011-addresses-and-their-keys.md).

Language codes are ISO 639-1, with one exception: `zh-TW` for traditional Chinese, because `zh` means simplified everywhere. Each service file translates codes into its own dialect.

## Another service

One file with `impl TranslationProvider`, an entry in `ProviderId` and in Settings, its limits, and tests against recorded answers. It sends through `http.rs`, never by itself. New: an entry in `EXTERNAL_ALLOWLIST` if Settings links to its page.

## Done when

The tests with recorded answers pass and, before a release, `cargo test --test translate_live -- --ignored` against the real MyMemory.
