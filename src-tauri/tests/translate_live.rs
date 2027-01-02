//! Live checks against the keyless default, through the real transport.
//!
//! `#[ignore]`d so CI and offline runs never depend on a third party. Run them
//! before a release, and whenever MyMemory might have changed:
//!
//!     cargo test --test translate_live -- --ignored
//!
//! They send fixed English sample sentences — never anything from a screen.

use otr_lib::capture::Rect;
use otr_lib::translate::{
    self, Block, ProviderId, TranslationInput, TranslationProvider, UreqTransport,
};

fn block(text: &str, y: i32) -> Block {
    Block {
        text: text.into(),
        bbox: Rect::new(-1500, y, 600, 30),
        confidence: None,
        line_height: 30,
        background: None,
        room: Default::default(),
    }
}

fn mymemory() -> Box<dyn TranslationProvider> {
    translate::build_provider(&Default::default(), None, UreqTransport::shared()).unwrap()
}

#[test]
#[ignore = "network: talks to api.mymemory.translated.net"]
fn mymemory_translates_a_two_block_capture_in_one_request_and_keeps_alignment() {
    let provider = mymemory();
    assert_eq!(provider.id(), ProviderId::MyMemory);

    let input = TranslationInput {
        blocks: vec![
            block("Save your changes before closing the window.", 100),
            block("The file could not be opened because it is in use.", 160),
        ],
        source: Some("en".into()),
        ocr_ms: 0,
    };
    let result =
        translate::translate_input(&input, Ok(provider.as_ref()), ProviderId::MyMemory, "tr");

    assert!(result.error.is_none(), "error: {:?}", result.error);
    assert!(result.alignment_ok, "segments did not come back one-to-one");
    assert_eq!(result.lines.len(), 2);
    for line in &result.lines {
        assert!(!line.translated.is_empty());
        assert_ne!(line.translated, line.source, "came back untranslated");
    }
    // Turkish output should contain Turkish letters.
    assert!(
        result
            .full_translation
            .chars()
            .any(|c| "çğıöşüÇĞİÖŞÜ".contains(c)),
        "doesn't look Turkish: {}",
        result.full_translation
    );
}

#[test]
#[ignore = "network: talks to api.mymemory.translated.net"]
fn mymemory_detects_the_source_when_the_app_could_not() {
    let provider = mymemory();
    let input = TranslationInput {
        blocks: vec![block("Guten Morgen", 0)],
        source: None,
        ocr_ms: 0,
    };
    let result =
        translate::translate_input(&input, Ok(provider.as_ref()), ProviderId::MyMemory, "tr");
    assert!(result.error.is_none(), "error: {:?}", result.error);
    assert!(result.alignment_ok);
}

#[test]
#[ignore = "network: talks to api.mymemory.translated.net"]
fn mymemory_hands_back_text_already_in_the_target_language() {
    let provider = mymemory();
    let input = TranslationInput {
        blocks: vec![block("Merhaba, nasılsın?", 0)],
        source: None,
        ocr_ms: 0,
    };
    let result =
        translate::translate_input(&input, Ok(provider.as_ref()), ProviderId::MyMemory, "tr");
    assert!(result.error.is_none(), "error: {:?}", result.error);
    assert!(result.same_language);
}

#[test]
#[ignore = "network: talks to api.mymemory.translated.net"]
fn a_paragraph_over_the_500_char_limit_is_split_and_still_aligned() {
    let provider = mymemory();
    let long = "This application reads the text inside the area you select on the screen. \
                It recognizes the words on your own computer without sending the picture anywhere. \
                Only the recognized words are sent to the translation service you have chosen. \
                The translation is then drawn on top of the original text, in the same place. \
                You can copy the original or the translation from the small panel next to it. \
                Press Escape at any time to close the overlay and return to what you were doing.                 Settings let you choose the language you read and the service that translates.";
    assert!(long.chars().count() > 500);
    let input = TranslationInput {
        blocks: vec![block(long, 0), block("Close the window.", 200)],
        source: Some("en".into()),
        ocr_ms: 0,
    };
    let result =
        translate::translate_input(&input, Ok(provider.as_ref()), ProviderId::MyMemory, "tr");
    assert!(result.error.is_none(), "error: {:?}", result.error);
    assert!(result.alignment_ok);
    assert_eq!(result.lines.len(), 2);
}
