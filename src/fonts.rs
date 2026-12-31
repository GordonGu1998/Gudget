//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::advanced::text::paragraph::Plain;
use iced::advanced::text::{
    Alignment as TextAlignment, LineHeight, Renderer as TextRenderer, Shaping, Text, Wrapping,
};
use iced::font::{Family, Stretch, Style, Weight};
use iced::{Font, Pixels, Renderer, Size, alignment};

// Import the Icon Font=============================================================================
use lucide_icons::LUCIDE_FONT_BYTES;

//==================================================================================================
// Constants
//==================================================================================================
// Define the Typeface of Every Program Inter Embedded Unmodified===================================
const FAMILY: &str = "Inter";
// Define the Font File of Inter Regular------------------------------------------------------------
/// The font file of Inter Regular.
pub const REGULAR_BYTES: &[u8] = include_bytes!("../assets/fonts/Inter/Inter-Regular.ttf");
// Define the Font File of Inter Bold---------------------------------------------------------------
/// The font file of Inter Bold.
pub const BOLD_BYTES: &[u8] = include_bytes!("../assets/fonts/Inter/Inter-Bold.ttf");

// Define Every Font a Program Loads at Its Start===================================================
/// Every font file a program loads at its start.
pub const BYTES: [&[u8]; 3] = [REGULAR_BYTES, BOLD_BYTES, LUCIDE_FONT_BYTES];

// Define the Regular Face of the Interface=========================================================
/// The regular font of the interface. Make it the default font of the program.
pub const REGULAR: Font = Font::with_name(FAMILY);

// Define the Bold Face of the Interface with Every Field Set Explicitly============================
/// The bold font of the interface.
pub const BOLD: Font = Font {
    family: Family::Name(FAMILY),
    weight: Weight::Bold,
    stretch: Stretch::Normal,
    style: Style::Normal,
};

// Define the Font of the Icons=====================================================================
/// The font of the icons. Write an [`Icon`](crate::Icon) with it.
pub const ICON: Font = Font::with_name("lucide");

//==================================================================================================
// Function Name: get_text_width
//   Description: Measure a line of text in a font of the interface.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
pub(crate) fn get_text_width(content: &str, size: f32, font: Font) -> f32 {
    Plain::<<Renderer as TextRenderer>::Paragraph>::new(Text {
        content: content.to_owned(),
        bounds: Size::INFINITE,
        size: Pixels(size),
        line_height: LineHeight::default(),
        font,
        align_x: TextAlignment::Default,
        align_y: alignment::Vertical::Top,
        shaping: Shaping::default(),
        wrapping: Wrapping::None,
    })
    .min_width()
}
