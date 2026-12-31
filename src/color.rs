//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::{Space, column, container, row, text};
use iced::{Alignment, Background, Color, Element, Length, Point, Radians, Size, border, gradient};

// Import Icons from the Lucide Icons Library=======================================================
use lucide_icons::Icon;

// Import the Area with a Knob======================================================================
use crate::drag_area::DragArea;

// Import the Typefaces=============================================================================
use crate::fonts;

// Import the Sizes of a Form and Its Text Box======================================================
use crate::form::{FORM_INPUT_WIDTH, get_text_box};

// Import the Shared Sizes==========================================================================
use crate::sizes::{FORM_GAP, FORM_ROW_HEIGHT, FORM_TEXT_PADDING, FORM_TEXT_SIZE};

// Import the Swatch of a Color=====================================================================
use crate::pill::get_color_swatch;

// Import the Card Floating above the Page==========================================================
use crate::popover::{Closing, Popover};

// Import the Styles of the Controls from the Style Module==========================================
use crate::style::{CONTROL_RADIUS, get_field_button_style, get_menu_style, get_quiet_text_style};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Size of the Field of Shades and of the Strip of Hues==================================
const FIELD_SIZE: Size = Size::new(252.0, 160.0);
const STRIP_SIZE: Size = Size::new(FIELD_SIZE.width, 18.0);

// Define the Padding and the Gap between the Parts of the Card=====================================
const PICKER_PADDING: f32 = 12.0;

// Define the Width of the Box Which Opens the Card=================================================
const COLOR_BOX_WIDTH: f32 = FORM_TEXT_SIZE * 9.5;

// Define the Number of Pure Hues around the Color Wheel============================================
const NUM_HUE: u8 = 6;

//==================================================================================================
// State
//==================================================================================================
// Declare a Box with a Color and the Card Which Mixes It===========================================
/// A box with a color, which opens a card to mix another one.
///
/// Keep it in the state of the program, show it with [`get_view`](Self::get_view) and pass every
/// event to [`update`](Self::update).
#[derive(Debug, Clone, PartialEq)]
pub struct ColorPicker {
    // Define the Color Whose Hue Stays When It Turns Gray==========================================
    color: [u8; 3],

    // Define the Hue the Saturation and the Brightness from Zero to One============================
    hue: f32,

    // Define the Saturation from 0 to 1============================================================
    saturation: f32,

    // Define the Brightness from 0 to 1============================================================
    brightness: f32,

    // Define the Text in the Box of the Color Code=================================================
    text: String,
}

//==================================================================================================
// Messages
//==================================================================================================
// Declare the Events of a Color Picker=============================================================
/// What the user did in the card of a [`ColorPicker`].
#[derive(Debug, Clone, PartialEq)]
pub enum ColorEvent {
    // Define the Saturation and the Brightness under the Knob of the Field=========================
    /// The saturation and the brightness chosen in the field, from 0 to 1.
    ShadeMoved(f32, f32),

    // Define the Hue under the Knob of the Strip===================================================
    /// The hue chosen on the strip, from 0 to 1.
    HueMoved(f32),

    // Define the Changes of the Color Code=========================================================
    /// The text in the box of the color code.
    CodeChanged(String),

    // Tell That the User Confirmed the Color Code==================================================
    /// The user confirmed the box of the color code with Enter, the Tab key or a press elsewhere.
    CodeSubmitted,
}

//==================================================================================================
// Implementation
//==================================================================================================
impl ColorPicker {
    //==============================================================================================
    // New Structure
    //==============================================================================================
    /// A picker that starts with a color, given as red, green and blue.
    pub fn new(color: [u8; 3]) -> Self {
        let [hue, saturation, brightness] = get_shade(color);
        Self {
            color,
            hue,
            saturation,
            brightness,
            text: get_code(color),
        }
    }

    //==============================================================================================
    // Function Name: get_color
    //   Description: Get the red the green and the blue of the color.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    /// The color as red, green and blue.
    pub fn get_color(&self) -> [u8; 3] {
        self.color
    }

    //==============================================================================================
    // Function Name: update
    //   Description: Take the color under a knob or the code typed in.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    /// Takes the color the user mixed or typed.
    ///
    /// A text that is no color code brings the last code back.
    pub fn update(&mut self, event: ColorEvent) {
        let get_share = |value: f32| {
            if value.is_finite() {
                value.clamp(0.0, 1.0)
            } else {
                0.0
            }
        };
        match event {
            ColorEvent::ShadeMoved(saturation, brightness) => {
                self.saturation = get_share(saturation);
                self.brightness = get_share(brightness);
                self.mix();
            }
            ColorEvent::HueMoved(hue) => {
                self.hue = get_share(hue);
                self.mix();
            }
            ColorEvent::CodeChanged(text) => self.text = text,

            // Go Back to the Last Color for a Text Which Is No Code================================
            ColorEvent::CodeSubmitted => {
                let color = read_code(&self.text).unwrap_or(self.color);
                if color == self.color {
                    self.text = get_code(color);
                } else {
                    *self = Self::new(color);
                }
            }
        }
    }

    //==============================================================================================
    // Function Name: mix
    //   Description: Mix the color of the two knobs and write its code.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn mix(&mut self) {
        self.color = get_mixed_color(self.hue, self.saturation, self.brightness);
        self.text = get_code(self.color);
    }

    //==============================================================================================
    // Function Name: get_view
    //   Description: Generate the box with the color which opens the card mixing it.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    /// The box with the color. A click opens the card, which stays open while the user mixes.
    pub fn get_view<'a, Message: 'static>(
        &self,
        on_event: impl Fn(ColorEvent) -> Message + 'a,
    ) -> Element<'a, Message> {
        let icon = text(Icon::ChevronDown.unicode())
            .font(fonts::ICON)
            .size(FORM_TEXT_SIZE)
            .style(get_quiet_text_style);
        let trigger = row![
            get_color_swatch(self.color, FORM_TEXT_SIZE),
            text(get_code(self.color)).size(FORM_TEXT_SIZE),
            Space::new().width(Length::Fill),
            icon,
        ]
        .spacing(2.0 * FORM_TEXT_PADDING)
        .width(Length::Fixed(COLOR_BOX_WIDTH))
        .height(Length::Fixed(FORM_ROW_HEIGHT))
        .padding([0.0, 2.0 * FORM_TEXT_PADDING])
        .align_y(Alignment::Center);

        // Keep the Card Open While a Knob Moves====================================================
        let popover = Popover::new(
            trigger.into(),
            self.get_mixer().map(on_event),
            get_field_button_style,
            Closing::Picker(|_| false),
        );
        Element::new(popover)
    }

    //==============================================================================================
    // Function Name: get_mixer
    //   Description: Generate the field of shades the strip of hues and the box of the code.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn get_mixer(&self) -> Element<'static, ColorEvent> {
        // Fade the Hue to White on the Left and to Black at the Bottom=============================
        let hue = get_iced_color(get_mixed_color(self.hue, 1.0, 1.0));
        let across = gradient::Linear::new(Radians::PI / 2.0)
            .add_stop(0.0, Color::WHITE)
            .add_stop(1.0, hue);
        let down = gradient::Linear::new(Radians::PI)
            .add_stop(0.0, Color::TRANSPARENT)
            .add_stop(1.0, Color::BLACK);
        let field = DragArea::new(
            FIELD_SIZE,
            vec![Background::from(across), Background::from(down)],
            Point::new(self.saturation, 1.0 - self.brightness),
            get_iced_color(self.color),
            |x, y| ColorEvent::ShadeMoved(x, 1.0 - y),
        );

        // Go through the Pure Hues from Red Back to Red============================================
        let hues = (0..=NUM_HUE).fold(gradient::Linear::new(Radians::PI / 2.0), |hues, step| {
            let share = f32::from(step) / f32::from(NUM_HUE);
            hues.add_stop(share, get_iced_color(get_mixed_color(share, 1.0, 1.0)))
        });
        let strip = DragArea::new(
            STRIP_SIZE,
            vec![Background::from(hues)],
            Point::new(self.hue, 0.0),
            hue,
            |x, _| ColorEvent::HueMoved(x),
        );

        // Show the Color beside Its Code===========================================================
        let color = get_iced_color(self.color);
        let sample = container("")
            .width(Length::Fill)
            .height(Length::Fixed(FORM_ROW_HEIGHT))
            .style(move |_| container::Style {
                background: Some(Background::Color(color)),
                border: border::rounded(CONTROL_RADIUS),
                ..container::Style::default()
            });
        let code = get_text_box("#000000", &self.text)
            .on_input(ColorEvent::CodeChanged)
            .on_submit(ColorEvent::CodeSubmitted)
            .width(Length::Fixed(FORM_INPUT_WIDTH));
        container(
            column![field, strip, row![sample, code].spacing(FORM_GAP)]
                .spacing(FORM_GAP)
                .width(Length::Fixed(FIELD_SIZE.width)),
        )
        .padding(PICKER_PADDING)
        .style(get_menu_style)
        .into()
    }
}

//==================================================================================================
// Function Name: get_iced_color
//   Description: Get the color of Iced for three channels.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_iced_color([red, green, blue]: [u8; 3]) -> Color {
    Color::from_rgb8(red, green, blue)
}

//==================================================================================================
// Function Name: get_code
//   Description: Write a color as the code used on web pages.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_code([red, green, blue]: [u8; 3]) -> String {
    format!("#{red:02X}{green:02X}{blue:02X}")
}

//==================================================================================================
// Function Name: read_code
//   Description: Read a color code of six or three digits with or without its sign.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn read_code(text: &str) -> Option<[u8; 3]> {
    let digits = text.trim().trim_start_matches('#');
    if !digits.chars().all(|digit| digit.is_ascii_hexdigit()) {
        return None;
    }
    let number = u32::from_str_radix(digits, 16).ok()?;
    let get_channels = |bits: u32, mask: u32| [2, 1, 0].map(|k| (number >> (k * bits)) & mask);
    match digits.len() {
        6 => Some(get_channels(8, 0xFF).map(|channel| channel as u8)),
        3 => Some(get_channels(4, 0xF).map(|channel| (channel * 0x11) as u8)),
        _ => None,
    }
}

//==================================================================================================
// Function Name: get_shade
//   Description: Get the hue the saturation and the brightness of a color.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_shade(color: [u8; 3]) -> [f32; 3] {
    let [red, green, blue] = color.map(|channel| f32::from(channel) / 255.0);
    let highest = red.max(green).max(blue);
    let span = highest - red.min(green).min(blue);
    if span == 0.0 {
        return [0.0, 0.0, highest];
    }

    // Measure the Hue from the Strongest Channel===================================================
    let hue = if highest == red {
        (green - blue) / span
    } else if highest == green {
        (blue - red) / span + 2.0
    } else {
        (red - green) / span + 4.0
    };
    let count = f32::from(NUM_HUE);
    [hue.rem_euclid(count) / count, span / highest, highest]
}

//==================================================================================================
// Function Name: get_mixed_color
//   Description: Mix a color from its hue its saturation and its brightness.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_mixed_color(hue: f32, saturation: f32, brightness: f32) -> [u8; 3] {
    let count = f32::from(NUM_HUE);
    [5.0, 3.0, 1.0].map(|shift| {
        let place = (shift + hue * count).rem_euclid(count);
        let fade = place.min(4.0 - place).clamp(0.0, 1.0);
        (255.0 * brightness * (1.0 - saturation * fade)).round() as u8
    })
}
