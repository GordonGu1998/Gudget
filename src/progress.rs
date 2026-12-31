//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::{progress_bar, row, text};
use iced::{Alignment, Element, Length};

// Import the Style of the Bar from the Style Module================================================
use crate::style::get_progress_style;

//==================================================================================================
// Constants
//==================================================================================================
// Define the Size of the Percentage and the Width Kept for It======================================
const PERCENT_TEXT_SIZE: f32 = 16.0;
const PERCENT_WIDTH: f32 = 3.0 * PERCENT_TEXT_SIZE;

// Define the Thickness of the Bar and the Gap before the Percentage================================
const BAR_THICKNESS: f32 = 10.0;
const BAR_GAP: f32 = 12.0;

//==================================================================================================
// Function Name: get_progress_bar
//   Description: Generate a bar with its percentage for a share from zero to one.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// A progress bar with its percentage, for a share from 0 to 1.
pub fn get_progress_bar<'a, Message: 'a>(fraction: f64) -> Element<'a, Message> {
    // Show an Empty Bar for a Share That Is Not a Number===========================================
    let fraction = if fraction.is_finite() {
        fraction.clamp(0.0, 1.0)
    } else {
        0.0
    };
    row![
        progress_bar(0.0..=1.0, fraction as f32)
            .girth(BAR_THICKNESS)
            .length(Length::Fill)
            .style(get_progress_style),
        text(format!("{:.0} %", 100.0 * fraction))
            .size(PERCENT_TEXT_SIZE)
            .width(PERCENT_WIDTH)
            .align_x(Alignment::End),
    ]
    .spacing(BAR_GAP)
    .align_y(Alignment::Center)
    .into()
}
