//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::Font;
use iced::font::{Family, Stretch, Style, Weight};

// Import the Icon Font=============================================================================
use lucide_icons::LUCIDE_FONT_BYTES;

//==================================================================================================
// Constants
//==================================================================================================
// Define the Typeface of Every Program Inter Embedded Unmodified===================================
pub const FAMILY: &str = "Inter";
pub const REGULAR_BYTES: &[u8] = include_bytes!("../assets/fonts/Inter/Inter-Regular.ttf");
pub const BOLD_BYTES: &[u8] = include_bytes!("../assets/fonts/Inter/Inter-Bold.ttf");

// Define Every Font a Program Loads at Its Start===================================================
pub const BYTES: [&[u8]; 3] = [REGULAR_BYTES, BOLD_BYTES, LUCIDE_FONT_BYTES];

// Define the Regular Face of the Interface=========================================================
pub const REGULAR: Font = Font::with_name(FAMILY);

// Define the Bold Face of the Interface with Every Field Set Explicitly============================
pub const BOLD: Font = Font {
    family: Family::Name(FAMILY),
    weight: Weight::Bold,
    stretch: Stretch::Normal,
    style: Style::Normal,
};

// Define the Font of the Icons=====================================================================
pub const ICON: Font = Font::with_name("lucide");
