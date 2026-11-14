//! Thin, non-interactive notices sliding out from the viewport's right edge.
use crate::render::Frame;
use std::time::Duration;
use unicode_segmentation::UnicodeSegmentation;

pub(super) const LIFETIME: Duration = Duration::from_millis(3000);
const ENTER_MS: f32 = 320.;
const EXIT_MS: f32 = 260.;
const FONT_SIZE: f32 = 17.;
const LINE_HEIGHT: f32 = 25.5;
const RIGHT: f32 = crate::render::W;
// The dialogue's soft top edge starts at y=536; leave a 12px gap.
const BOTTOM: f32 = 524.;

pub(super) fn draw(frame: &mut Frame, message: &str, elapsed: Duration) {
    if elapsed >= LIFETIME {
        return;
    }
    let ms = elapsed.as_secs_f32() * 1000.;
    let entering = (ms / ENTER_MS).clamp(0., 1.);
    let enter = 1. - (1. - entering).powi(3);
    let exiting = ((ms - (LIFETIME.as_millis() as f32 - EXIT_MS)) / EXIT_MS).clamp(0., 1.);
    let exit = exiting * exiting * (3. - 2. * exiting);
    let alpha = enter * (1. - exit);
    if alpha <= 0. {
        return;
    }

    let units: f32 = message.graphemes(true).map(advance).sum();
    let width = (units * FONT_SIZE + 68.).clamp(248., 416.);
    let (text, lines) = wrap(message, (width - 68.) / FONT_SIZE);
    let height = LINE_HEIGHT * lines as f32 + 6.5;
    // The strip starts fully offscreen; clipping keeps it attached to the
    // viewport edge throughout entry and departure, including letterboxing.
    let x = RIGHT - width + (1. - enter + exit) * width;
    let y = BOTTOM - height;
    frame.begin_overlay();

    // A transparent leading edge blends into the picture; pale mist blue
    // deepens gently toward the window edge. All color variation is horizontal.
    let pale = [0.90, 0.97, 0.99, 0.92 * alpha];
    frame.horizontal_gradient([x, y, 36., height], [0.90, 0.97, 0.99, 0.], pale);
    frame.horizontal_gradient(
        [x + 36., y, width - 36., height],
        pale,
        [0.63, 0.82, 0.91, 0.96 * alpha],
    );
    frame.horizontal_gradient(
        [x, y, width, 1.],
        [0.96, 0.99, 1., 0.],
        [0.96, 0.99, 1., 0.55 * alpha],
    );
    frame.text(
        "toast",
        text,
        [x + 44., y + 3.25, width - 60., height - 6.5],
        FONT_SIZE,
        [47, 75, 94, (255. * alpha).round() as u8],
    );
}

// Bound long error messages to three lines; the complete original message is
// retained in the click diagnostics. Graphemes keep punctuation/combining marks
// intact, and explicit breaks also handle paths without word boundaries.
fn advance(grapheme: &str) -> f32 {
    if grapheme.is_ascii() { 0.65 } else { 1. }
}

fn wrap(message: &str, max_units: f32) -> (String, usize) {
    let mut lines = vec![String::new()];
    let mut units = 0.;
    for grapheme in message.graphemes(true) {
        let line_break = grapheme == "\n" || grapheme == "\r\n";
        if line_break || units + advance(grapheme) > max_units {
            if lines.len() == 3 {
                let last = lines.last_mut().unwrap();
                if let Some((index, _)) = last.grapheme_indices(true).next_back() {
                    last.truncate(index);
                }
                last.push('…');
                break;
            }
            lines.push(String::new());
            units = 0.;
        }
        if !line_break {
            lines.last_mut().unwrap().push_str(grapheme);
            units += advance(grapheme);
        }
    }
    (lines.join("\n"), lines.len())
}
