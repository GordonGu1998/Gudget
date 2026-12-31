//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::{Container, container};
use iced::{Alignment, Element, Length};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Gap between a Control over a Plot and the Edge of the Plot============================
/// Gap between a control and the edge of the plot below it.
pub const OVERLAY_GAP: f32 = 12.0;

//==================================================================================================
// Function Name: get_overlay
//   Description: Place a control over a plot at a corner or an edge of it.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// Places a control at a corner or an edge of a plot.
///
/// Put it above the plot in a `stack`.
pub fn get_overlay<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
    align_x: Alignment,
    align_y: Alignment,
) -> Container<'a, Message> {
    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(align_x)
        .align_y(align_y)
        .padding(OVERLAY_GAP)
}
