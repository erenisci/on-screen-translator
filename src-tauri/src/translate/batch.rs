//! Packing segments into requests, and putting the answers back in order.
//!
//! Invariant 4 says one outbound request per capture, never one per line.
//! That holds for every provider whose request can carry a whole capture. The
//! keyless default cannot: MyMemory rejects any query over 500 characters
//! (measured, ADR-0006). So segments are packed greedily into as FEW requests
//! as the provider's limit allows — one for any ordinary capture — and a
//! paragraph too long for a single request is split at sentence boundaries.
//! It is never one request per line or per block.

use super::{TranslateError, TranslationProvider};

/// What came back, in the order it was sent.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    /// One translation per input segment, or `None` if any request came back
    /// with a different number of segments than it carried (TD-06).
    pub segments: Option<Vec<String>>,
    /// The whole translation, paragraphs separated by a blank line. Always
    /// present, so the panel has something honest to show even when the
    /// overlay can't draw in place.
    pub full_text: String,
    pub requests: usize,
}

/// One piece of one segment. A segment is split into several pieces only when
/// it alone exceeds the provider's per-request limit.
#[derive(Debug, Clone, PartialEq)]
struct Piece {
    segment: usize,
    text: String,
}

/// Separator providers see between segments when they take a single string.
/// Counted against the budget so a packed request never exceeds the limit.
const SEPARATOR_CHARS: usize = 1;

pub fn translate_all(
    provider: &dyn TranslationProvider,
    segments: &[String],
    source: Option<&str>,
    target: &str,
) -> Result<Outcome, TranslateError> {
    let max_chars = provider.max_chars_per_request().max(1);
    let max_segments = provider.max_segments_per_request().max(1);

    let pieces: Vec<Piece> = segments
        .iter()
        .enumerate()
        .flat_map(|(segment, text)| {
            split_long(text, max_chars)
                .into_iter()
                .map(move |text| Piece { segment, text })
        })
        .collect();

    let chunks = pack(&pieces, max_chars, max_segments);

    let mut translated_pieces: Vec<Option<String>> = vec![None; pieces.len()];
    let mut raw_outputs: Vec<String> = Vec::new();
    let mut aligned = true;

    for chunk in &chunks {
        let texts: Vec<String> = chunk.iter().map(|&i| pieces[i].text.clone()).collect();
        let answer = provider.translate(&texts, source, target)?;

        raw_outputs.push(answer.join("\n"));
        if answer.len() == texts.len() {
            for (slot, text) in chunk.iter().zip(answer) {
                translated_pieces[*slot] = Some(text);
            }
        } else {
            aligned = false;
        }
    }

    if !aligned {
        return Ok(Outcome {
            segments: None,
            full_text: raw_outputs.join("\n\n"),
            requests: chunks.len(),
        });
    }

    // Reassemble: pieces of one segment are rejoined with a space, the way
    // they were split.
    let mut out: Vec<String> = vec![String::new(); segments.len()];
    for (piece, translated) in pieces.iter().zip(translated_pieces) {
        let translated = translated.unwrap_or_default();
        let slot = &mut out[piece.segment];
        if !slot.is_empty() {
            slot.push(' ');
        }
        slot.push_str(translated.trim());
    }

    Ok(Outcome {
        full_text: out.join("\n\n"),
        segments: Some(out),
        requests: chunks.len(),
    })
}

/// Greedy packing: fill a request until the next piece would overflow it.
/// Order is preserved, which is what makes reassembly trivial.
fn pack(pieces: &[Piece], max_chars: usize, max_segments: usize) -> Vec<Vec<usize>> {
    let mut chunks: Vec<Vec<usize>> = Vec::new();
    let mut current: Vec<usize> = Vec::new();
    let mut used = 0usize;

    for (index, piece) in pieces.iter().enumerate() {
        let len = piece.text.chars().count();
        let cost = if current.is_empty() {
            len
        } else {
            len + SEPARATOR_CHARS
        };
        if !current.is_empty() && (used + cost > max_chars || current.len() >= max_segments) {
            chunks.push(std::mem::take(&mut current));
            used = 0;
        }
        used += if current.is_empty() {
            len
        } else {
            len + SEPARATOR_CHARS
        };
        current.push(index);
    }
    if !current.is_empty() {
        chunks.push(current);
    }
    chunks
}

/// Split a segment that is longer than one request may carry.
///
/// Prefers sentence boundaries, then word boundaries, and only cuts inside a
/// word when a single "word" is itself longer than the limit (a URL, a hash).
fn split_long(text: &str, max_chars: usize) -> Vec<String> {
    if text.chars().count() <= max_chars {
        return vec![text.to_string()];
    }

    let mut out = Vec::new();
    let mut current = String::new();

    for sentence in sentences(text) {
        for unit in fit_words(sentence, max_chars) {
            let needed = if current.is_empty() {
                unit.chars().count()
            } else {
                current.chars().count() + 1 + unit.chars().count()
            };
            if needed > max_chars && !current.is_empty() {
                out.push(std::mem::take(&mut current));
            }
            if !current.is_empty() {
                current.push(' ');
            }
            current.push_str(&unit);
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

/// Sentences, keeping their terminal punctuation. Splits after `.`, `!`, `?`
/// and the CJK full stops when followed by whitespace or end of text.
fn sentences(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let chars: Vec<(usize, char)> = text.char_indices().collect();

    for (i, &(byte, c)) in chars.iter().enumerate() {
        let terminal = matches!(c, '.' | '!' | '?' | '。' | '！' | '？');
        let next_is_break = chars.get(i + 1).map_or(true, |&(_, n)| n.is_whitespace());
        let cjk = matches!(c, '。' | '！' | '？');
        if terminal && (next_is_break || cjk) {
            let end = byte + c.len_utf8();
            let sentence = text[start..end].trim();
            if !sentence.is_empty() {
                out.push(sentence);
            }
            start = end;
        }
    }
    let rest = text[start..].trim();
    if !rest.is_empty() {
        out.push(rest);
    }
    out
}

/// A sentence as units no longer than `max_chars`: whole if it fits, else
/// word-packed, else hard-cut.
fn fit_words(sentence: &str, max_chars: usize) -> Vec<String> {
    if sentence.chars().count() <= max_chars {
        return vec![sentence.to_string()];
    }
    let mut out = Vec::new();
    let mut current = String::new();
    for word in sentence.split_whitespace() {
        for part in hard_cut(word, max_chars) {
            let needed = if current.is_empty() {
                part.chars().count()
            } else {
                current.chars().count() + 1 + part.chars().count()
            };
            if needed > max_chars && !current.is_empty() {
                out.push(std::mem::take(&mut current));
            }
            if !current.is_empty() {
                current.push(' ');
            }
            current.push_str(&part);
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

fn hard_cut(word: &str, max_chars: usize) -> Vec<String> {
    let chars: Vec<char> = word.chars().collect();
    chars
        .chunks(max_chars)
        .map(|c| c.iter().collect())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::translate::testing::{Behaviour, FakeProvider};

    fn strings(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn an_ordinary_capture_is_exactly_one_request() {
        let fake = FakeProvider::new(Behaviour::Echo("t:"));
        let segments = strings(&["File", "Edit", "Save your changes before closing."]);
        let outcome = translate_all(&fake, &segments, Some("en"), "tr").unwrap();

        assert_eq!(outcome.requests, 1);
        assert_eq!(fake.call_count(), 1);
        assert_eq!(
            outcome.segments.unwrap(),
            strings(&["t:File", "t:Edit", "t:Save your changes before closing."])
        );
    }

    #[test]
    fn a_small_limit_packs_as_few_requests_as_it_can_never_one_per_segment() {
        let mut fake = FakeProvider::new(Behaviour::Echo(""));
        fake.max_chars = 20;
        // 9 + 1 + 9 = 19 fits; the third pushes past 20.
        let segments = strings(&["aaaaaaaaa", "bbbbbbbbb", "ccccccccc", "ddddddddd"]);
        let outcome = translate_all(&fake, &segments, None, "tr").unwrap();

        assert_eq!(outcome.requests, 2);
        let calls = fake.calls.lock().unwrap();
        assert_eq!(calls[0], strings(&["aaaaaaaaa", "bbbbbbbbb"]));
        assert_eq!(calls[1], strings(&["ccccccccc", "ddddddddd"]));
        // ...and the answers come back in the original order.
        assert_eq!(outcome.segments.unwrap(), segments);
    }

    #[test]
    fn no_request_ever_exceeds_the_providers_limit() {
        let mut fake = FakeProvider::new(Behaviour::Echo(""));
        fake.max_chars = 60;
        let long = "The first sentence is here. The second one follows it closely. \
                    A third sentence arrives! And is there a fourth? Yes there is.";
        let segments = strings(&[long, "short", long]);
        translate_all(&fake, &segments, None, "tr").unwrap();

        for call in fake.calls.lock().unwrap().iter() {
            let size: usize =
                call.iter().map(|s| s.chars().count()).sum::<usize>() + call.len() - 1;
            assert!(size <= 60, "request of {size} chars exceeds the limit");
        }
    }

    #[test]
    fn a_paragraph_split_across_requests_is_rejoined_in_order() {
        let mut fake = FakeProvider::new(Behaviour::Echo(""));
        fake.max_chars = 30;
        let paragraph = "One sentence here. Another sentence there. A last one.";
        let outcome = translate_all(&fake, &strings(&[paragraph]), None, "tr").unwrap();

        assert!(outcome.requests >= 2);
        assert_eq!(outcome.segments.unwrap(), strings(&[paragraph]));
    }

    #[test]
    fn a_merged_answer_is_reported_as_misaligned_not_guessed() {
        let fake = FakeProvider::new(Behaviour::Merge);
        let outcome = translate_all(&fake, &strings(&["a", "b"]), None, "tr").unwrap();
        assert_eq!(outcome.segments, None);
        assert_eq!(outcome.full_text, "a b");
    }

    #[test]
    fn a_provider_error_propagates() {
        let fake = FakeProvider::new(Behaviour::Fail(TranslateError::RateLimited));
        let err = translate_all(&fake, &strings(&["a"]), None, "tr").unwrap_err();
        assert_eq!(err, TranslateError::RateLimited);
    }

    #[test]
    fn the_segment_cap_is_respected_too() {
        struct Capped(FakeProvider);
        impl TranslationProvider for Capped {
            fn id(&self) -> crate::translate::ProviderId {
                self.0.id()
            }
            fn translate(
                &self,
                s: &[String],
                a: Option<&str>,
                b: &str,
            ) -> Result<Vec<String>, TranslateError> {
                self.0.translate(s, a, b)
            }
            fn max_chars_per_request(&self) -> usize {
                10_000
            }
            fn max_segments_per_request(&self) -> usize {
                2
            }
        }
        let capped = Capped(FakeProvider::new(Behaviour::Echo("")));
        let outcome =
            translate_all(&capped, &strings(&["a", "b", "c", "d", "e"]), None, "tr").unwrap();
        assert_eq!(outcome.requests, 3);
    }

    #[test]
    fn sentences_keep_their_punctuation_and_ignore_decimal_points() {
        assert_eq!(
            sentences("Version 2.5 is out. Update now! Ready?"),
            vec!["Version 2.5 is out.", "Update now!", "Ready?"]
        );
        assert_eq!(
            sentences("日本語です。次の文。"),
            vec!["日本語です。", "次の文。"]
        );
    }

    #[test]
    fn an_unbreakable_token_is_hard_cut_rather_than_sent_oversized() {
        let token = "x".repeat(25);
        let parts = split_long(&token, 10);
        assert_eq!(parts.len(), 3);
        assert!(parts.iter().all(|p| p.chars().count() <= 10));
        assert_eq!(parts.concat(), token);
    }

    #[test]
    fn limits_count_characters_not_bytes() {
        // 400 Turkish characters is ~470 bytes; MyMemory's limit is in chars.
        let turkish = "ğ".repeat(400);
        assert_eq!(split_long(&turkish, 480).len(), 1);
    }
}
