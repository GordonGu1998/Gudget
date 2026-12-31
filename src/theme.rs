//==================================================================================================
// Import
//==================================================================================================
// Import the Lazy Initialization from the Standard Library=========================================
use std::sync::LazyLock;

// Import Components from the Iced Library==========================================================
use iced::theme::Palette;
use iced::theme::palette::{Danger, Extended};
use iced::{Color, color};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Red of the Light Theme Which Also Fills the Surfaces of the Dark One==================
const DEEP_RED: Color = color!(0xC3423F);

// Define the Red of Texts and Borders on the Dark Cards============================================
const BRIGHT_RED: Color = color!(0xF87171);

// Define the Palette of the Light Theme with White Cards and a Blue Accent=========================
const LIGHT_PALETTE: Palette = Palette {
    background: color!(0xFFFFFF),
    text: color!(0x1C1D21),
    primary: color!(0x2563EB),
    success: color!(0x12664F),
    warning: color!(0xB77E33),
    danger: DEEP_RED,
};

// Define the Palette of the Dark Theme with Gray Cards and a Blue Accent===========================
const DARK_PALETTE: Palette = Palette {
    background: color!(0x222327),
    text: color!(0xE4E5E7),
    primary: color!(0x2F67D8),
    success: color!(0x12664F),
    warning: color!(0xFFC14E),
    danger: BRIGHT_RED,
};

// Define the Tinted Window behind the Cards in Each Theme==========================================
const LIGHT_WINDOW: Color = color!(0xECEEF2);
const DARK_WINDOW: Color = color!(0x141518);

// Define the Accent of Selected Labels in Each Theme===============================================
const LIGHT_ACCENT_TEXT: Color = color!(0x1D4ED8);
const DARK_ACCENT_TEXT: Color = color!(0x8AB4F8);

// Define the Colors of the Lines of a Plot in Their Fixed Order in Each Theme======================
const LIGHT_LINES: [Color; 6] = [
    color!(0x2563EB),
    color!(0xDD5A0C),
    color!(0x0A9A7C),
    color!(0x7A4BDC),
    color!(0xA87900),
    color!(0xC22F7C),
];
const DARK_LINES: [Color; 6] = [
    color!(0x4C86F0),
    color!(0xE5702B),
    color!(0x14A98C),
    color!(0x9A7BEB),
    color!(0xC08F16),
    color!(0xDE5796),
];

// Define the Colors of the Signs of a Text Box in Each Theme=======================================
const LIGHT_SIGNS: SignColors = SignColors {
    waiting: color!(0xB45309),
    confirmed: color!(0x047857),
    refused: color!(0xDC2626),
};
const DARK_SIGNS: SignColors = SignColors {
    waiting: color!(0xFBBF24),
    confirmed: color!(0x34D399),
    refused: BRIGHT_RED,
};

// Define the Veil That Dims the Window behind a Dialog=============================================
pub(crate) const VEIL: Color = color!(0x000000, 0.45);

// Build Each Theme Once So the Frames Only Clone It================================================
static LIGHT_THEME: LazyLock<iced::Theme> = LazyLock::new(|| {
    iced::Theme::custom_with_fn("Gudget Light", LIGHT_PALETTE, get_extended_palette)
});
static DARK_THEME: LazyLock<iced::Theme> = LazyLock::new(|| {
    iced::Theme::custom_with_fn("Gudget Dark", DARK_PALETTE, get_extended_palette)
});

//==================================================================================================
// Options
//==================================================================================================
// Declare the Themes a User Chooses From===========================================================
/// The themes a user chooses from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeOption {
    // Define the Light Theme=======================================================================
    /// Always the light theme.
    Light,

    // Define the Dark Theme========================================================================
    /// Always the dark theme.
    Dark,

    // Define the Theme That Follows the Operating System===========================================
    /// The theme of the operating system.
    System,
}

//==================================================================================================
// State
//==================================================================================================
// Declare the Colors of a Text Which Waits Is Confirmed or Is Refused==============================
pub(crate) struct SignColors {
    pub waiting: Color,
    pub confirmed: Color,
    pub refused: Color,
}

//==================================================================================================
// Implementation
//==================================================================================================
impl ThemeOption {
    //==============================================================================================
    // Function Name: resolve
    //   Description: Resolve the option to a concrete theme following the mode of the system.
    //     Edit Date: Dec 29th, 2026.
    //==============================================================================================
    /// The theme to give to Iced.
    ///
    /// `system_mode` matters only for [`System`](Self::System), which is dark when the system names
    /// no mode.
    pub fn resolve(self, system_mode: iced::theme::Mode) -> iced::Theme {
        // Take the Dark Theme When the System States No Mode=======================================
        match (self, system_mode) {
            (Self::Light, _) | (Self::System, iced::theme::Mode::Light) => LIGHT_THEME.clone(),
            (Self::Dark | Self::System, _) => DARK_THEME.clone(),
        }
    }
}

//==================================================================================================
// Function Name: get_extended_palette
//   Description: Extend a palette with the surfaces of the cards and of red notices.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn get_extended_palette(palette: Palette) -> Extended {
    let mut extended = Extended::generate(palette);
    extended.background.weakest = extended.background.base;

    // Fill Surfaces with the Deep Red in Both Themes So a White Text Stays Readable on Them========
    let filled = Danger::generate(DEEP_RED, palette.background, palette.text);
    extended.danger.weak = filled.weak;
    extended
}

//==================================================================================================
// Function Name: get_window_color
//   Description: Get the tinted window color that sits behind the cards of a theme.
//     Edit Date: Dec 3rd, 2026.
//==================================================================================================
/// The color of the window behind the cards.
pub fn get_window_color(theme: &iced::Theme) -> Color {
    if theme.extended_palette().is_dark {
        DARK_WINDOW
    } else {
        LIGHT_WINDOW
    }
}

//==================================================================================================
// Function Name: get_accent_text
//   Description: Get the accent of selected labels readable on the window and on the cards.
//     Edit Date: Dec 3rd, 2026.
//==================================================================================================
/// The accent color for texts, readable on the window and on the cards.
pub fn get_accent_text(theme: &iced::Theme) -> Color {
    if theme.extended_palette().is_dark {
        DARK_ACCENT_TEXT
    } else {
        LIGHT_ACCENT_TEXT
    }
}

//==================================================================================================
// Function Name: get_window_style
//   Description: Get the style of the window in the tint behind the cards.
//     Edit Date: Dec 29th, 2026.
//==================================================================================================
/// The background and the text color of the window. Pass it to the `style` of the program.
pub fn get_window_style(theme: &iced::Theme) -> iced::theme::Style {
    iced::theme::Style {
        background_color: get_window_color(theme),
        text_color: theme.palette().text,
    }
}

//==================================================================================================
// Function Name: get_line_colors
//   Description: Get the colors of the lines of a plot told apart by color-blind readers too.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// Six colors for the lines of a plot, in their fixed order.
///
/// Color-blind readers can tell them apart too.
pub fn get_line_colors(is_dark: bool) -> [Color; 6] {
    if is_dark { DARK_LINES } else { LIGHT_LINES }
}

//==================================================================================================
// Function Name: get_sign_colors
//   Description: Get the colors of the signs of a text box readable on the cards.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
pub(crate) fn get_sign_colors(theme: &iced::Theme) -> SignColors {
    if theme.extended_palette().is_dark {
        DARK_SIGNS
    } else {
        LIGHT_SIGNS
    }
}
