//==================================================================================================
// Import
//==================================================================================================
// Import the Length of Time from the Standard Library==============================================
use std::time::Duration;

// Import Components from the Iced Library==========================================================
use iced::advanced::Renderer as _;
use iced::advanced::renderer::Quad;
use iced::advanced::text::{Alignment, LineHeight, Renderer as _, Shaping, Text, Wrapping};
use iced::time::Instant;
use iced::{Background, Color, Font, Pixels, Point, Rectangle, Renderer, Size, Theme, alignment};

// Import Icons from the Lucide Icons Library=======================================================
use lucide_icons::Icon;

// Import the Typeface the Sizes of a Form and the Style of What Opens from a Control===============
use crate::fonts;
use crate::sizes::{FORM_GAP, FORM_TEXT_PADDING, FORM_TEXT_SIZE};
use crate::style::{CONTROL_BORDER_WIDTH, get_menu_style, get_sign_border};
use crate::theme::{SignColors, get_sign_colors};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Size of a Sign and the Space It Takes at the End of a Text Box========================
const SIGN_SIZE: f32 = FORM_TEXT_SIZE * 0.85;
const SIGN_GAP: f32 = FORM_TEXT_PADDING + CONTROL_BORDER_WIDTH;
pub const SIGN_ROOM: f32 = SIGN_SIZE + 1.25 * SIGN_GAP;

// Define the Text Size the Height and the Distance of the Note under a Text Box====================
const NOTE_TEXT_SIZE: f32 = FORM_TEXT_SIZE * 0.8;
const NOTE_HEIGHT: f32 = NOTE_TEXT_SIZE + 1.5 * FORM_GAP;
const NOTE_DISTANCE: f32 = 4.0;

// Define the Longest Typed Text Which a Note Repeats===============================================
const NOTE_LETTERS: usize = 16;

// Define How Long the Signs Stay and How Long They Fade============================================
const CONFIRMED_TIME: Duration = Duration::from_millis(1000);
const REFUSED_TIME: Duration = Duration::from_millis(5000);
const FADE_TIME: Duration = Duration::from_millis(250);

// Define the Difference between Two Equal Numbers in Different Texts===============================
const SAME: f64 = 1.0e-12;

//==================================================================================================
// Options
//==================================================================================================
// Declare What a Text Box Tells the User===========================================================
#[derive(Debug, Clone, PartialEq)]
pub enum Sign {
    // Define a Changed Text the Program Does Not Have Yet==========================================
    Waiting,

    // Define a Text the Program Has Taken==========================================================
    Confirmed,

    // Define a Text the Program Has Not Taken with the Reason======================================
    Refused(String),
}

//==================================================================================================
// State
//==================================================================================================
// Declare a Sign on the Screen with the Visible Part of Its Box====================================
pub struct Mark {
    // Define the Sign to Draw======================================================================
    pub sign: Sign,

    // Define the Place of the Box==================================================================
    pub bounds: Rectangle,

    // Define the Part of the Box in Sight==========================================================
    pub clip: Rectangle,

    // Define the Width of the Typed Text===========================================================
    pub text_width: f32,

    // Define the Opacity from 0 to 1===============================================================
    pub opacity: f32,
}

//==================================================================================================
// Implementation
//==================================================================================================
impl Sign {
    //==============================================================================================
    // Function Name: judge
    //   Description: Tell what became of a typed text from the texts before and after it.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    pub fn judge(before: &str, typed: &str, after: &str) -> Self {
        let (typed, after) = (typed.trim(), after.trim());
        let is_same = match (get_number(typed), get_number(after)) {
            (Some(typed), Some(after)) => {
                (typed - after).abs() <= SAME * typed.abs().max(after.abs())
            }
            _ => typed == after,
        };

        // Take Another Text of a Box without Numbers as a Tidier One===============================
        let is_kept = before.trim() == after;
        if is_same || (!is_kept && get_number(after).is_none()) {
            return Self::Confirmed;
        }

        // Name the Reason and the Text the Box Has Now=============================================
        let shown = if typed.chars().count() > NOTE_LETTERS {
            let start = typed.chars().take(NOTE_LETTERS - 1).collect::<String>();
            format!("{start}…")
        } else {
            typed.to_owned()
        };
        let reason = if typed.is_empty() {
            String::from("The box was empty.")
        } else if get_number(after).is_some() && get_number(typed).is_none() {
            format!("“{shown}” is not a number.")
        } else {
            format!("“{shown}” is not allowed here.")
        };
        let result = match (is_kept, after.is_empty()) {
            (true, true) => String::new(),
            (true, false) => format!(" Kept {after}."),
            (false, _) => format!(" Set to {after}."),
        };
        Self::Refused(reason + &result)
    }

    //==============================================================================================
    // Function Name: get_opacity
    //   Description: Get the strength of a sign at a time and when to draw it again.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    pub fn get_opacity(&self, since: Instant, now: Instant) -> Option<(f32, Instant)> {
        let time = match self {
            Self::Refused(_) => REFUSED_TIME,
            Self::Waiting | Self::Confirmed => CONFIRMED_TIME,
        };
        let age = now.saturating_duration_since(since);
        if age < time {
            return Some((1.0, since + time));
        }
        let left = (time + FADE_TIME).checked_sub(age)?;
        let share = left.as_secs_f32() / FADE_TIME.as_secs_f32();
        (share > 0.0).then_some((share, now))
    }

    //==============================================================================================
    // Function Name: get_look
    //   Description: Get the color and the icon of a sign.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn get_look(&self, colors: &SignColors) -> (Color, Icon) {
        match self {
            Self::Waiting => (colors.waiting, Icon::CornerDownLeft),
            Self::Confirmed => (colors.confirmed, Icon::Check),
            Self::Refused(_) => (colors.refused, Icon::CircleAlert),
        }
    }
}

impl Mark {
    //==============================================================================================
    // Function Name: draw
    //   Description: Draw the border the icon and the note of a sign over its box.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    pub fn draw(&self, renderer: &mut Renderer, theme: &Theme, window: Rectangle) {
        let (color, icon) = self.sign.get_look(&get_sign_colors(theme));
        let color = color.scale_alpha(self.opacity);
        let bounds = self.bounds;
        let get_frame = |color| Quad {
            bounds,
            border: get_sign_border(color),
            ..Quad::default()
        };

        // Leave the Icon Out Where the Text Needs Its Place========================================
        let has_room = self.text_width + 2.0 * SIGN_ROOM <= bounds.width;
        renderer.with_layer(self.clip, |renderer| {
            // Cover the Border of the Box So Its Color Does Not Shine through at the Corners=======
            if self.opacity >= 1.0 {
                let surface = theme.palette().background;
                renderer.fill_quad(get_frame(surface), Color::TRANSPARENT);
            }
            renderer.fill_quad(get_frame(color), Color::TRANSPARENT);
            if has_room {
                let left = bounds.x + bounds.width - SIGN_GAP - SIGN_SIZE;
                let place = Point::new(left, bounds.center_y());
                let icon = get_line(
                    icon.unicode().to_string(),
                    SIGN_SIZE,
                    fonts::ICON,
                    bounds.size(),
                );
                renderer.fill_text(icon, place, color, self.clip);
            }
        });
        if let Sign::Refused(note) = &self.sign {
            self.draw_note(renderer, theme, window, note);
        }
    }

    //==============================================================================================
    // Function Name: draw_note
    //   Description: Draw the reason under the box or above it where the window ends.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn draw_note(&self, renderer: &mut Renderer, theme: &Theme, window: Rectangle, note: &str) {
        let width = fonts::get_text_width(note, NOTE_TEXT_SIZE, fonts::REGULAR);
        let size = Size::new((width + 2.0 * FORM_GAP).ceil(), NOTE_HEIGHT.round());
        let right = window.x + window.width - size.width - FORM_GAP;
        let below = self.bounds.y + self.bounds.height + NOTE_DISTANCE;
        let top = if below + size.height > window.y + window.height {
            self.bounds.y - NOTE_DISTANCE - size.height
        } else {
            below
        };
        let place = Point::new(self.bounds.x.min(right).max(window.x), top);
        let bounds = Rectangle::new(place, size);

        // Take the Surface of Everything That Opens from a Control=================================
        let style = get_menu_style(theme);
        let (mut border, mut shadow) = (style.border, style.shadow);
        border.color = border.color.scale_alpha(self.opacity);
        shadow.color = shadow.color.scale_alpha(self.opacity);
        let surface = style
            .background
            .unwrap_or(Background::Color(Color::TRANSPARENT));
        let quad = Quad {
            bounds,
            border,
            shadow,
            ..Quad::default()
        };
        renderer.with_layer(window, |renderer| {
            renderer.fill_quad(quad, surface.scale_alpha(self.opacity));
            let color = theme.palette().text.scale_alpha(self.opacity);
            let place = Point::new(bounds.x + FORM_GAP, bounds.center_y());
            let text = get_line(
                note.to_owned(),
                NOTE_TEXT_SIZE,
                fonts::REGULAR,
                bounds.size(),
            );
            renderer.fill_text(text, place, color, window);
        });
    }
}

//==================================================================================================
// Functions
//==================================================================================================
//==================================================================================================
// Function Name: get_number
//   Description: Read a finite number from a text.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn get_number(text: &str) -> Option<f64> {
    text.parse::<f64>().ok().filter(|value| value.is_finite())
}

//==================================================================================================
// Function Name: get_line
//   Description: Get a line of text placed by the middle of its left end.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn get_line(content: String, size: f32, font: Font, space: Size) -> Text {
    Text {
        content,
        bounds: space,
        size: Pixels(size),
        line_height: LineHeight::default(),
        font,
        align_x: Alignment::Default,
        align_y: alignment::Vertical::Center,
        shaping: Shaping::default(),
        wrapping: Wrapping::None,
    }
}
