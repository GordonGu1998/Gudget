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

// Define the Accents Readable on the Cards and Unlike the Signs of a Text Box======================
const LIGHT_BLUE: AccentColors = AccentColors {
    fill: color!(0x2563EB),
    text: color!(0x1D4ED8),
};
const DARK_BLUE: AccentColors = AccentColors {
    fill: color!(0x2F67D8),
    text: color!(0x8AB4F8),
};
const LIGHT_PURPLE: AccentColors = AccentColors {
    fill: color!(0x8549D1),
    text: color!(0x7436BD),
};
const DARK_PURPLE: AccentColors = AccentColors {
    fill: color!(0x8454C6),
    text: color!(0xBDA3EE),
};

// Define the Palette of the Light Theme with White Cards and a Blue Accent=========================
const LIGHT_PALETTE: Palette = Palette {
    background: color!(0xFFFFFF),
    text: color!(0x1C1D21),
    primary: LIGHT_BLUE.fill,
    success: color!(0x12664F),
    warning: color!(0xB77E33),
    danger: DEEP_RED,
};

// Define the Palette of the Dark Theme with Gray Cards and a Blue Accent===========================
const DARK_PALETTE: Palette = Palette {
    background: color!(0x222327),
    text: color!(0xE4E5E7),
    primary: DARK_BLUE.fill,
    success: color!(0x12664F),
    warning: color!(0xFFC14E),
    danger: BRIGHT_RED,
};

// Define the Tinted Window behind the Cards in Each Theme==========================================
const LIGHT_WINDOW: Color = color!(0xECEEF2);
const DARK_WINDOW: Color = color!(0x141518);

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

// Build Each Theme Once per Accent So the Frames Only Clone It=====================================
static LIGHT_THEMES: LazyLock<[iced::Theme; 2]> = LazyLock::new(|| {
    [
        get_theme("Gudget Light", LIGHT_PALETTE, LIGHT_BLUE),
        get_theme("Gudget Light Purple", LIGHT_PALETTE, LIGHT_PURPLE),
    ]
});
static DARK_THEMES: LazyLock<[iced::Theme; 2]> = LazyLock::new(|| {
    [
        get_theme("Gudget Dark", DARK_PALETTE, DARK_BLUE),
        get_theme("Gudget Dark Purple", DARK_PALETTE, DARK_PURPLE),
    ]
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

// Declare the Accents a Program Chooses From=======================================================
/// The accent colors a program chooses from.
///
/// The list is short on purpose. Each accent is easy to read in both themes and cannot be mistaken
/// for the amber, green and red signs of a text box.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Accent {
    // Define the Accent of a Program Which Chooses None============================================
    /// Blue, the default.
    #[default]
    Blue,

    // Define the Other Accent======================================================================
    /// Purple.
    Purple,
}

//==================================================================================================
// State
//==================================================================================================
// Declare the Color of the Filled Parts and the One of the Texts of an Accent======================
struct AccentColors {
    // Define the Color of Filled Areas=============================================================
    fill: Color,

    // Define the Color of Texts and Icons==========================================================
    text: Color,
}

// Declare the Colors of a Text Which Waits Is Confirmed or Is Refused==============================
pub(crate) struct SignColors {
    // Define the Color of a Waiting Number=========================================================
    pub waiting: Color,

    // Define the Color of a Confirmed Number=======================================================
    pub confirmed: Color,

    // Define the Color of a Refused Number=========================================================
    pub refused: Color,
}

//==================================================================================================
// Implementation
//==================================================================================================
impl ThemeOption {
    //==============================================================================================
    // Function Name: resolve
    //   Description: Resolve the option to a concrete theme with the blue accent.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    /// The theme to give to Iced, with the blue accent.
    ///
    /// `system_mode` matters only for [`System`](Self::System), which is dark when the system names
    /// no mode.
    pub fn resolve(self, system_mode: iced::theme::Mode) -> iced::Theme {
        self.resolve_with(Accent::Blue, system_mode)
    }

    //==============================================================================================
    // Function Name: resolve_with
    //   Description: Resolve the option to a concrete theme with an accent.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    /// The theme to give to Iced, with the accent of your program.
    ///
    /// Choose the accent once for the whole program. `system_mode` works as in
    /// [`resolve`](Self::resolve).
    pub fn resolve_with(self, accent: Accent, system_mode: iced::theme::Mode) -> iced::Theme {
        // Take the Dark Theme When the System States No Mode=======================================
        let [blue, purple] = match (self, system_mode) {
            (Self::Light, _) | (Self::System, iced::theme::Mode::Light) => &*LIGHT_THEMES,
            (Self::Dark | Self::System, _) => &*DARK_THEMES,
        };
        match accent {
            Accent::Blue => blue.clone(),
            Accent::Purple => purple.clone(),
        }
    }
}

//==================================================================================================
// Function Name: get_theme
//   Description: Build a theme from the palette of its cards and the color of an accent.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn get_theme(name: &'static str, palette: Palette, accent: AccentColors) -> iced::Theme {
    let palette = Palette {
        primary: accent.fill,
        ..palette
    };
    iced::Theme::custom_with_fn(name, palette, get_extended_palette)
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
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
/// The accent color for texts, readable on the window and on the cards.
pub fn get_accent_text(theme: &iced::Theme) -> Color {
    let (blue, purple) = if theme.extended_palette().is_dark {
        (DARK_BLUE, DARK_PURPLE)
    } else {
        (LIGHT_BLUE, LIGHT_PURPLE)
    };
    if theme.palette().primary == purple.fill {
        purple.text
    } else {
        blue.text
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
