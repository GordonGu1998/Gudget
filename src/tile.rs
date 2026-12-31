//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::{button, column, row, text};
use iced::{Alignment, Element, Length};

// Import the Style of the Tiles from the Style Module==============================================
use crate::style::get_tile_style;

//==================================================================================================
// Constants
//==================================================================================================
// Define the Font Size of the Label of a Tile======================================================
const TILE_TEXT_SIZE: f32 = 18.0;

// Define the Padding of a Tile the Spacing between Its Visual and Its Label and between Tiles======
const TILE_PADDING: f32 = 12.0;
const TILE_CONTENT_SPACING: f32 = 10.0;
const TILE_SPACING: f32 = 8.0;

//==================================================================================================
// Function Name: get_tile_selector
//   Description: Generate a row of equal width tiles with a visual and a label.
//     Edit Date: Dec 3rd, 2026.
//==================================================================================================
/// A row of large tiles, each with a picture over its label, to choose one of them.
pub fn get_tile_selector<'a, Message, T>(
    items: Vec<(T, Element<'a, Message>, &'a str)>,
    active: T,
    on_selected: fn(T) -> Message,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
    T: Copy + PartialEq + 'a,
{
    // Define One Tile per Option Highlighting the Active One=======================================
    let tiles = items.into_iter().fold(
        row![].spacing(TILE_SPACING).width(Length::Fill),
        |tiles, (id, visual, label)| {
            // Define the Visual above the Label====================================================
            let content = column![visual, text(label).size(TILE_TEXT_SIZE)]
                .spacing(TILE_CONTENT_SPACING)
                .width(Length::Fill)
                .align_x(Alignment::Center);

            // Define the Button Which Selects the Option===========================================
            tiles.push(
                button(content)
                    .on_press(on_selected(id))
                    .padding(TILE_PADDING)
                    .width(Length::FillPortion(1))
                    .style(get_tile_style(id == active)),
            )
        },
    );

    // Return the Row===============================================================================
    tiles.into()
}
