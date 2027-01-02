//! Lines -> blocks -> paragraphs. Pure, and tested like it (docs/architecture.md).
//!
//! The engine hands back lines. A translation provider given lines returns
//! fragments translated out of context — "Save" and "as" and "PDF" each on
//! their own. Grouping lines into blocks first is what makes the single
//! batched request (invariant 4) carry sentences, while the per-line boxes
//! survive so the in-place overlay still knows where to draw.

use crate::capture::Rect;

use super::OcrLine;

/// A vertical gap wider than this fraction of the median line height starts a
/// new block. Tuned to sit between normal line spacing (~0.2-0.4 of the line
/// height) and paragraph spacing.
const BLOCK_GAP_RATIO: f64 = 0.75;

/// A line longer than this is prose, not a menu item or a list entry.
const LIST_ITEM_MAX_CHARS: usize = 40;

/// A line that has already been mapped into virtual-desktop space.
#[derive(Debug, Clone)]
pub struct PositionedLine {
    pub text: String,
    pub bbox: Rect,
    pub confidence: Option<f32>,
}

/// Text in a cell of a table is short. Two columns of prose are not taken for
/// a table.
const CELL_MAX_CHARS: usize = 25;

/// Put the lines in reading order, group them into blocks, and build the text
/// that gets translated.
///
/// A line continues a block only if it stands directly under its last line:
/// close to it, over the same width, and with nothing in between. What is in
/// between is answered by `apart`, which looks at the picture: another ground
/// colour, or a ruled line. So the cells of a table, coloured bars and columns
/// beside each other stay apart, and each translation lands on its own text.
pub fn assemble(
    lines: Vec<PositionedLine>,
    apart: &dyn Fn(&Rect, &Rect) -> bool,
) -> (Vec<OcrLine>, String) {
    if lines.is_empty() {
        return (Vec::new(), String::new());
    }

    let gap_limit = (median_height(&lines) as f64 * BLOCK_GAP_RATIO).max(1.0);
    let rows = rows(lines);

    let mut blocks: Vec<Vec<PositionedLine>> = Vec::new();
    // The row above, as (block, its line in that row).
    let mut above: Vec<(usize, PositionedLine)> = Vec::new();
    for row in rows {
        // For each line of this row the one it might continue. A line under
        // two others at once belongs to neither.
        let under: Vec<Option<usize>> = row
            .iter()
            .map(|line| {
                let mut found = (0..above.len()).filter(|&i| {
                    let upper = &above[i].1.bbox;
                    f64::from(line.bbox.y - upper.bottom()) <= gap_limit
                        && stand_over_each_other(upper, &line.bbox)
                });
                let first = found.next()?;
                found.next().is_none().then_some(first)
            })
            .collect();
        let new_entry = new_table_entries(&above, &row, &under);

        let mut here = Vec::with_capacity(row.len());
        let mut taken = vec![false; above.len()];
        for ((line, under), new_entry) in row.into_iter().zip(under).zip(new_entry) {
            let continued = under.filter(|&i| {
                !taken[i]
                    && !new_entry
                    && same_size(&above[i].1, &line)
                    && !apart(&above[i].1.bbox, &line.bbox)
            });
            let block = match continued {
                Some(i) => {
                    taken[i] = true;
                    above[i].0
                }
                None => {
                    blocks.push(Vec::new());
                    blocks.len() - 1
                }
            };
            blocks[block].push(line.clone());
            here.push((block, line));
        }
        // A row of other texts, a few pixels higher or lower, must not end a
        // paragraph whose next line is still to come: keep what may go on.
        let row_top = here.iter().map(|(_, l)| l.bbox.y).min().unwrap_or(0);
        for old in above {
            let may_go_on = f64::from(row_top - old.1.bbox.bottom()) <= gap_limit
                && !here
                    .iter()
                    .any(|(_, l)| stand_over_each_other(&old.1.bbox, &l.bbox));
            if may_go_on {
                here.push(old);
            }
        }
        here.sort_by_key(|(_, l)| l.bbox.x);
        above = here;
    }

    // A menu or a list is tightly spaced too, but each line is its own item:
    // joined, "Open recent files Save as template" is translated as one
    // run-on sentence and drawn in the narrowest item's box.
    let blocks = blocks.into_iter().flat_map(|block| {
        if looks_like_a_list(&block) {
            block.into_iter().map(|line| vec![line]).collect()
        } else {
            vec![block]
        }
    });

    let mut assembled: Vec<OcrLine> = Vec::new();
    let mut text = String::new();
    for (block_id, block) in blocks.enumerate() {
        if block_id > 0 {
            text.push_str("\n\n");
        }
        for (i, line) in block.into_iter().enumerate() {
            // Inside a block the lines are one paragraph, so they are joined
            // with a space rather than a newline: a provider translates a
            // sentence far better than it translates its halves.
            if i > 0 {
                text.push(' ');
            }
            text.push_str(&line.text);
            assembled.push(OcrLine {
                text: line.text,
                bbox: line.bbox,
                confidence: line.confidence,
                block_id: block_id as u32,
            });
        }
    }

    (assembled, text)
}

/// Lines beside each other form a row, left to right; rows go from top to
/// bottom. Boxes are measured from ink, so those of one row differ by a pixel
/// or two: sorting by the top edge alone would read a table row in any order.
fn rows(mut lines: Vec<PositionedLine>) -> Vec<Vec<PositionedLine>> {
    lines.sort_by_key(|l| (l.bbox.y, l.bbox.x));
    let mut rows: Vec<Vec<PositionedLine>> = Vec::new();
    for line in lines {
        let middle = line.bbox.y + line.bbox.h / 2;
        match rows.last_mut() {
            Some(row)
                if middle < row[0].bbox.bottom()
                    && !row
                        .iter()
                        .any(|l| stand_over_each_other(&l.bbox, &line.bbox)) =>
            {
                row.push(line);
            }
            _ => rows.push(vec![line]),
        }
    }
    for row in &mut rows {
        row.sort_by_key(|l| l.bbox.x);
    }
    rows
}

/// They share at least half the width of the narrower one.
fn stand_over_each_other(a: &Rect, b: &Rect) -> bool {
    let shared = a.right().min(b.right()) - a.x.max(b.x);
    shared > 0 && shared * 2 >= a.w.min(b.w)
}

fn is_cell(line: &PositionedLine) -> bool {
    line.text.trim().chars().count() <= CELL_MAX_CHARS
}

/// Which lines of this row are entries of their own in a table, and not the
/// second line inside a cell. At least two short texts beside each other stand
/// under two others, and either the one furthest left starts like an entry, or
/// most of them had room for the next word and did not take it.
fn new_table_entries(
    above: &[(usize, PositionedLine)],
    row: &[PositionedLine],
    under: &[Option<usize>],
) -> Vec<bool> {
    let pair = |i: usize| -> Option<usize> {
        let upper = (*under.get(i)?)?;
        (is_cell(&above[upper].1) && is_cell(&row[i])).then_some(upper)
    };
    let mut entries = vec![false; row.len()];
    let mut start = 0;
    while start < row.len() {
        let Some(first) = pair(start) else {
            start += 1;
            continue;
        };
        let mut end = start + 1;
        while pair(end).is_some_and(|upper| upper == first + (end - start)) {
            end += 1;
        }
        if end - start >= 2 {
            let (upper, lower) = (&above[first].1, &row[start]);
            let with_room = (0..end - start - 1)
                .filter(|i| {
                    had_room_for(
                        &above[first + i].1,
                        &row[start + i],
                        &above[first + i + 1].1,
                    )
                })
                .count();
            let is_entry = (starts_like_an_item(lower) && !carries_over(upper))
                || with_room * 2 > end - start - 1;
            entries[start..end].fill(is_entry);
        }
        start = end;
    }
    entries
}

/// Whether the first word of `lower` would have fitted behind `upper`, before
/// the next column begins.
fn had_room_for(upper: &PositionedLine, lower: &PositionedLine, next: &PositionedLine) -> bool {
    let chars = lower.text.chars().count().max(1) as i32;
    let word = lower.text.split_whitespace().next().unwrap_or_default();
    let word_w = lower.bbox.w * (word.chars().count() as i32 + 1) / chars;
    // Two heights for the space between two columns.
    upper.bbox.right() + word_w + 2 * upper.bbox.h <= next.bbox.x
}

/// A title and the small text under it are not one sentence. Ink is measured,
/// so a line with letters below the baseline is taller at the same size; the
/// limit leaves room for that and for a line without tall letters.
fn same_size(a: &PositionedLine, b: &PositionedLine) -> bool {
    let (small, large) = (a.bbox.h.min(b.bbox.h), a.bbox.h.max(b.bbox.h));
    f64::from(large) <= f64::from(small) * 1.7
}

/// Short lines that each start like a new item, with nothing that marks a
/// sentence carrying over. A wrapped sentence almost always continues on a
/// line that starts in lower case ("...could not be saved, / because..."),
/// or breaks after a comma or a hyphen, so prose stays one block. German
/// capitalizes nouns, which is why line length is checked as well.
fn looks_like_a_list(lines: &[PositionedLine]) -> bool {
    if lines.len() < 2 {
        return false;
    }
    let short = lines
        .iter()
        .all(|l| l.text.trim().chars().count() <= LIST_ITEM_MAX_CHARS);
    short
        && lines.iter().all(starts_like_an_item)
        && !lines[..lines.len() - 1].iter().any(carries_over)
}

fn starts_like_an_item(line: &PositionedLine) -> bool {
    line.text.trim_start().chars().next().is_some_and(|c| {
        c.is_uppercase()
            || c.is_ascii_digit()
            || matches!(c, '•' | '·' | '-' | '*' | '–' | '▸' | '►')
    })
}

fn carries_over(line: &PositionedLine) -> bool {
    line.text.trim_end().ends_with([',', '-', '–', ';'])
}

/// Median rather than mean: one tall heading shouldn't move the gap limit for
/// the body text under it.
fn median_height(lines: &[PositionedLine]) -> i32 {
    let mut heights: Vec<i32> = lines.iter().map(|l| l.bbox.h).collect();
    heights.sort_unstable();
    heights[heights.len() / 2].max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// On one even ground.
    fn assemble(lines: Vec<PositionedLine>) -> (Vec<OcrLine>, String) {
        super::assemble(lines, &|_, _| false)
    }

    fn blocks(text: &str) -> Vec<&str> {
        text.split("\n\n").collect()
    }

    fn line(text: &str, x: i32, y: i32, w: i32, h: i32) -> PositionedLine {
        PositionedLine {
            text: text.to_string(),
            bbox: Rect::new(x, y, w, h),
            confidence: None,
        }
    }

    #[test]
    fn nothing_in_nothing_out() {
        let (lines, text) = assemble(vec![]);
        assert!(lines.is_empty());
        assert_eq!(text, "");
    }

    #[test]
    fn tightly_spaced_lines_become_one_paragraph() {
        // 16 px lines, 4 px apart: ordinary line spacing.
        let (lines, text) = assemble(vec![
            line("The quick brown fox", 0, 0, 200, 16),
            line("jumps over the lazy dog", 0, 20, 220, 16),
        ]);
        assert_eq!(text, "The quick brown fox jumps over the lazy dog");
        assert!(lines.iter().all(|l| l.block_id == 0));
    }

    #[test]
    fn a_paragraph_gap_starts_a_new_block() {
        // 16 px lines; the third sits 24 px below the second.
        let (lines, text) = assemble(vec![
            line("First paragraph", 0, 0, 200, 16),
            line("still first", 0, 20, 180, 16),
            line("Second paragraph", 0, 60, 200, 16),
        ]);
        assert_eq!(text, "First paragraph still first\n\nSecond paragraph");
        assert_eq!(
            lines.iter().map(|l| l.block_id).collect::<Vec<_>>(),
            vec![0, 0, 1]
        );
    }

    #[test]
    fn lines_are_sorted_into_reading_order_whatever_order_they_arrive_in() {
        let (lines, text) = assemble(vec![
            line("third", 0, 60, 100, 16),
            line("second", 300, 0, 100, 16),
            line("first", 0, 0, 100, 16),
        ]);
        assert_eq!(
            lines.iter().map(|l| l.text.as_str()).collect::<Vec<_>>(),
            vec!["first", "second", "third"]
        );
        // Beside each other, far apart: two texts, not one sentence.
        assert_eq!(text, "first\n\nsecond\n\nthird");
    }

    #[test]
    fn block_grouping_follows_the_text_size_not_a_fixed_pixel_gap() {
        // The same 20 px gap: a paragraph break for 8 px text, ordinary
        // spacing for 40 px text. A hard-coded gap gets one of these wrong.
        let (small, _) = assemble(vec![line("a", 0, 0, 100, 8), line("b", 0, 28, 100, 8)]);
        assert_eq!(small[1].block_id, 1);

        let (large, _) = assemble(vec![line("a", 0, 0, 100, 40), line("b", 0, 60, 100, 40)]);
        assert_eq!(large[1].block_id, 0);
    }

    #[test]
    fn overlapping_boxes_do_not_start_a_block() {
        // OCR boxes for adjacent lines routinely overlap by a pixel or two,
        // which makes the gap negative.
        let (lines, _) = assemble(vec![
            line("one", 0, 0, 100, 20),
            line("two", 0, 18, 100, 20),
        ]);
        assert!(lines.iter().all(|l| l.block_id == 0));
    }

    #[test]
    fn a_single_line_is_one_block_and_the_text_is_itself() {
        let (lines, text) = assemble(vec![line("Solo", -500, 40, 80, 14)]);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].block_id, 0);
        assert_eq!(lines[0].bbox, Rect::new(-500, 40, 80, 14));
        assert_eq!(text, "Solo");
    }

    #[test]
    fn every_line_keeps_its_own_box_so_the_overlay_can_position_it() {
        let (lines, _) = assemble(vec![
            line("one", -1920, 0, 100, 16),
            line("two", -1900, 20, 120, 16),
        ]);
        assert_eq!(lines[0].bbox, Rect::new(-1920, 0, 100, 16));
        assert_eq!(lines[1].bbox, Rect::new(-1900, 20, 120, 16));
    }

    #[test]
    fn block_ids_are_contiguous_and_start_at_zero() {
        let (lines, _) = assemble(vec![
            line("a", 0, 0, 100, 10),
            line("b", 0, 40, 100, 10),
            line("c", 0, 80, 100, 10),
        ]);
        assert_eq!(
            lines.iter().map(|l| l.block_id).collect::<Vec<_>>(),
            vec![0, 1, 2]
        );
    }

    #[test]
    fn a_menu_is_split_into_one_block_per_item() {
        let (lines, text) = assemble(vec![
            line("Open recent files", 0, 0, 170, 18),
            line("Save as template", 0, 22, 160, 18),
            line("Print preview", 0, 44, 130, 18),
            line("Export to PDF", 0, 66, 130, 18),
        ]);
        assert_eq!(
            text,
            "Open recent files\n\nSave as template\n\nPrint preview\n\nExport to PDF"
        );
        assert_eq!(
            lines.iter().map(|l| l.block_id).collect::<Vec<_>>(),
            vec![0, 1, 2, 3]
        );
    }

    #[test]
    fn wrapped_prose_stays_one_block() {
        // Short lines, but the sentence carries over in lower case.
        let (lines, _) = assemble(vec![
            line("Your changes will be", 0, 0, 170, 18),
            line("lost if you close", 0, 22, 150, 18),
            line("without saving.", 0, 44, 140, 18),
        ]);
        assert!(lines.iter().all(|l| l.block_id == 0));
    }

    #[test]
    fn capitalized_lines_that_break_after_a_comma_stay_one_block() {
        let (lines, _) = assemble(vec![
            line("Die Datei ist zu groß,", 0, 0, 190, 18),
            line("Bitte Speicher freigeben", 0, 22, 200, 18),
        ]);
        assert!(lines.iter().all(|l| l.block_id == 0));
    }

    #[test]
    fn long_capitalized_lines_are_prose_not_a_list() {
        let (lines, _) = assemble(vec![
            line(
                "Die Datei konnte wegen fehlender Berechtigungen nicht",
                0,
                0,
                480,
                18,
            ),
            line(
                "Gespeichert werden und bleibt deshalb unverändert offen",
                0,
                22,
                490,
                18,
            ),
        ]);
        assert!(lines.iter().all(|l| l.block_id == 0));
    }

    #[test]
    fn cells_beside_each_other_are_never_joined() {
        let (_, text) = assemble(vec![
            line("will be back in spring", 282, 0, 223, 16),
            line("sold out", 161, 1, 57, 12),
            line("Garden table", 43, 1, 90, 12),
        ]);
        assert_eq!(
            blocks(&text),
            ["Garden table", "sold out", "will be back in spring"]
        );
    }

    #[test]
    fn a_cell_of_two_lines_stays_one_text() {
        let (_, text) = assemble(vec![
            line("Wooden", 43, 74, 59, 12),
            line("45 dollars", 160, 74, 69, 12),
            line("arrives in three days, already put", 283, 74, 227, 16),
            line("chair", 44, 94, 33, 12),
            line("together", 282, 94, 61, 16),
        ]);
        assert_eq!(
            blocks(&text),
            [
                "Wooden chair",
                "45 dollars",
                "arrives in three days, already put together"
            ]
        );
    }

    #[test]
    fn tight_rows_of_a_table_stay_apart_in_small_letters_too() {
        let (_, text) = assemble(vec![
            line("First guest", 41, 0, 72, 16),
            line("upper floor", 157, 0, 78, 16),
            line("before lunch", 274, 0, 86, 12),
            line("Second guest", 41, 22, 95, 16),
            line("ground floor", 156, 22, 89, 16),
            line("after dinner", 273, 22, 82, 12),
        ]);
        assert_eq!(blocks(&text).len(), 6, "{text}");

        let (_, text) = assemble(vec![
            line("pen", 0, 0, 25, 14),
            line("blue", 120, 0, 30, 14),
            line("ruler", 0, 20, 35, 14),
            line("red", 120, 20, 24, 14),
        ]);
        assert_eq!(blocks(&text), ["pen", "blue", "ruler", "red"]);
    }

    #[test]
    fn texts_of_several_lines_beside_each_other_are_read_one_by_one() {
        let (_, text) = assemble(vec![
            line("The blue part is", 650, 165, 109, 16),
            line("the white part is", 790, 165, 113, 16),
            line("for members", 650, 185, 90, 12),
            line("open to all", 791, 185, 74, 16),
            line("only", 651, 205, 29, 16),
        ]);
        assert_eq!(
            blocks(&text),
            [
                "The blue part is for members only",
                "the white part is open to all"
            ]
        );
    }

    #[test]
    fn columns_of_prose_that_are_not_level_are_read_one_by_one() {
        let (_, text) = assemble(vec![
            line("the first column tells one story", 0, 0, 220, 16),
            line("and the second tells another", 300, 9, 200, 16),
            line("which goes on here", 0, 20, 130, 16),
            line("which also goes on", 300, 29, 130, 16),
        ]);
        assert_eq!(
            blocks(&text),
            [
                "the first column tells one story which goes on here",
                "and the second tells another which also goes on"
            ]
        );
    }

    #[test]
    fn what_the_picture_keeps_apart_is_not_joined() {
        // Blue, white and red bars, one under the other.
        let bars = vec![
            line("the door opens at nine", 650, 35, 161, 16),
            line("please wait behind the line", 651, 57, 187, 16),
            line("do not enter without a ticket", 651, 79, 200, 12),
        ];
        let (_, text) = super::assemble(bars, &|_, _| true);
        assert_eq!(blocks(&text).len(), 3, "{text}");
    }

    #[test]
    fn a_table_says_nothing_about_the_text_beside_it() {
        let (_, text) = assemble(vec![
            line("from 60", 161, 0, 54, 12),
            line("The blue part is", 650, 3, 109, 16),
            line("the white part is", 790, 3, 113, 16),
            line("dollars", 161, 20, 46, 12),
            line("for members", 650, 23, 90, 12),
            line("open to all", 791, 23, 74, 16),
        ]);
        // "from 60" has all the room in the world before the next text.
        assert!(text.contains("The blue part is for members"), "{text}");
        assert!(text.contains("the white part is open to all"), "{text}");
    }

    #[test]
    fn a_title_and_the_small_text_under_it_are_two_texts() {
        let (_, text) = assemble(vec![
            line("Getting started", 0, 0, 280, 38),
            line("install the program first", 0, 46, 170, 16),
            line("and open it once", 0, 66, 120, 16),
        ]);
        assert_eq!(
            blocks(&text),
            [
                "Getting started",
                "install the program first and open it once"
            ]
        );
    }

    #[test]
    fn a_row_a_few_pixels_off_ends_no_paragraph_beside_it() {
        let (_, text) = assemble(vec![
            line("dollars", 161, 0, 46, 12),
            line("for members", 650, 5, 90, 12),
            line("open to all", 791, 5, 74, 16),
            line("the red part is", 930, -15, 98, 16),
            line("closed today", 930, 5, 90, 16),
            line("the white part is", 790, -15, 113, 16),
            line("The blue part is", 650, -15, 109, 16),
        ]);
        for whole in [
            "The blue part is for members",
            "the white part is open to all",
            "the red part is closed today",
        ] {
            assert!(text.contains(whole), "{text}");
        }
    }
}
