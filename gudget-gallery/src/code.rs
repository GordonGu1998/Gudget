//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::text::Span;
use iced::{Color, Font, Theme, color};

// Import the Accent of the Keywords================================================================
use gudget::theme::get_accent_text;

//==================================================================================================
// Constants
//==================================================================================================
// Define the Font of the Code Which Every System Brings Along======================================
pub const CODE_FONT: Font = if cfg!(target_os = "macos") {
    Font::with_name("Menlo")
} else if cfg!(target_os = "windows") {
    Font::with_name("Consolas")
} else {
    Font::MONOSPACE
};

// Define the Length of a Line of the Files=========================================================
const LINE_LENGTH: usize = 100;

// Define the Words of the Language=================================================================
const KEYWORDS: &str = "as const else enum false fn for if impl in let match mod move mut pub ref \
    return self Self static struct true use where while";

// Define the Colors of the Texts and the Numbers in Each Theme=====================================
const LIGHT_TEXT: Color = color!(0x9A3412);
const DARK_TEXT: Color = color!(0xF0AA6E);
const LIGHT_NUMBER: Color = color!(0x0F766E);
const DARK_NUMBER: Color = color!(0x5FD4C4);

// Define the Opacity of a Comment==================================================================
const COMMENT_OPACITY: f32 = 0.65;

//==================================================================================================
// Options
//==================================================================================================
// Declare the Kinds of a Piece of Code=============================================================
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Token {
    // Mark Text without a Special Meaning==========================================================
    Plain,

    // Mark a Word of the Language==================================================================
    Keyword,

    // Mark a Text in Quotes========================================================================
    Text,

    // Mark a Number================================================================================
    Number,

    // Mark a Comment===============================================================================
    Comment,
}

//==================================================================================================
// Function Name: get_clean_source
//   Description: Drop the headers of a file and the padding of its comments.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
pub fn get_clean_source(source: &str) -> String {
    let divider = "=".repeat(LINE_LENGTH / 2);
    let mut lines: Vec<&str> = Vec::new();
    let mut is_header = false;
    for line in source.lines() {
        let is_comment = line.trim_start().starts_with("//");
        let is_divider = is_comment
            && line
                .trim_start()
                .trim_start_matches('/')
                .starts_with(&divider);
        if is_divider {
            is_header = !is_header;
        } else if !is_header {
            lines.push(if is_comment {
                line.trim_end_matches(['=', '-'])
            } else {
                line
            });
        }
    }

    // Keep One Empty Line at Most and None at the Start of a Block=================================
    let mut clean = String::new();
    let mut last = "{";
    for line in lines {
        if !(line.is_empty() && (last.is_empty() || last.ends_with('{'))) {
            clean.push_str(line);
            clean.push('\n');
            last = line;
        }
    }
    clean
}

//==================================================================================================
// Function Name: get_tokens
//   Description: Split code into pieces of one kind each.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
pub fn get_tokens(source: &str) -> Vec<(Token, String)> {
    let mut tokens: Vec<(Token, String)> = Vec::new();
    let mut rest = source;
    while let Some(first) = rest.chars().next() {
        let get_run = |is_part: fn(char) -> bool| {
            rest.find(|letter: char| !is_part(letter))
                .unwrap_or(rest.len())
        };
        let is_word_part = |letter: char| letter.is_alphanumeric() || letter == '_';
        let (token, length) = if rest.starts_with("//") {
            (Token::Comment, rest.find('\n').unwrap_or(rest.len()))
        } else if first == '"' {
            (Token::Text, get_text_length(rest))
        } else if first.is_ascii_digit() {
            let is_part = |letter: char| letter.is_alphanumeric() || letter == '_';
            (Token::Number, get_run(is_part))
        } else if is_word_part(first) {
            let length = get_run(is_word_part);
            let word = &rest[..length];
            if KEYWORDS.split_whitespace().any(|other| other == word) {
                (Token::Keyword, length)
            } else {
                (Token::Plain, length)
            }
        } else {
            (Token::Plain, first.len_utf8())
        };

        // Join a Piece with the One before It of the Same Kind=====================================
        let (piece, after) = rest.split_at(length);
        match tokens.last_mut() {
            Some((last, text)) if *last == token => text.push_str(piece),
            _ => tokens.push((token, piece.to_owned())),
        }
        rest = after;
    }
    tokens
}

//==================================================================================================
// Function Name: get_text_length
//   Description: Get the length of a text with both of its quotation marks.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_text_length(source: &str) -> usize {
    let mut is_escaped = false;
    for (index, letter) in source.char_indices().skip(1) {
        match letter {
            _ if is_escaped => is_escaped = false,
            '\\' => is_escaped = true,
            '"' => return index + 1,
            _ => {}
        }
    }
    source.len()
}

//==================================================================================================
// Function Name: get_spans
//   Description: Color the pieces of code for a theme.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
pub fn get_spans(source: &str, theme: &Theme) -> Vec<Span<'static, ()>> {
    let is_dark = theme.extended_palette().is_dark;
    let text = theme.palette().text;
    get_tokens(source)
        .into_iter()
        .map(|(token, piece)| {
            Span::new(piece).color(match token {
                Token::Plain => text,
                Token::Keyword => get_accent_text(theme),
                Token::Text => {
                    if is_dark {
                        DARK_TEXT
                    } else {
                        LIGHT_TEXT
                    }
                }
                Token::Number => {
                    if is_dark {
                        DARK_NUMBER
                    } else {
                        LIGHT_NUMBER
                    }
                }
                Token::Comment => text.scale_alpha(COMMENT_OPACITY),
            })
        })
        .collect()
}
