//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::{Button, button, row, text, toggler};
use iced::{Alignment, Element, Length};

// Import the Icons=================================================================================
use lucide_icons::Icon;

// Import the Icon Font=============================================================================
use crate::fonts;

// Import the Sizes of Cards and Forms==============================================================
use crate::card::CARD_TITLE_SIZE;
use crate::form::{FORM_GAP, FORM_TEXT_SIZE};

// Import the Tooltip===============================================================================
use crate::help::get_tip;

// Import the Styles of the Buttons=================================================================
use crate::style::{get_primary_button_style, get_quiet_button_style, get_toggle_button_style};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Text Size and the Padding of a Button in the Corner of a Card=========================
/// Text size of a button in the corner of a card.
pub const HEADER_TEXT_SIZE: f32 = FORM_TEXT_SIZE * 0.8;
/// Padding above and beside the text of a button in the corner of a card.
pub const HEADER_PADDING: [f32; 2] = [3.0, 8.0];

//==================================================================================================
// Options
//==================================================================================================
// Declare What a Click on the Reset Button Does Now================================================
/// What a click on the reset button of a card does now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResetKind {
    // Define the Card Holding Values That a Click Clears===========================================
    /// The click resets the values of the card.
    Reset,

    // Define the Card Just Cleared Whose Values a Click Brings Back================================
    /// The card was just reset, and the click brings its values back.
    Undo,

    // Define the Card Already Cleared with Nothing to Bring Back Where a Click Does Nothing========
    /// The card already holds its first values, and the button is dimmed.
    Nothing,
}

//==================================================================================================
// Function Name: get_primary_button
//   Description: Generate the solid button of the main action dimmed without a message.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// The solid button for the main action.
///
/// It is dimmed without a message.
pub fn get_primary_button<'a, Message: Clone + 'a>(
    label: &'a str,
    on_press: Option<Message>,
) -> Button<'a, Message> {
    button(text(label).size(FORM_TEXT_SIZE).center())
        .style(get_primary_button_style)
        .on_press_maybe(on_press)
}

//==================================================================================================
// Function Name: get_quiet_button
//   Description: Generate the outlined button of a secondary action dimmed without a message.
//     Edit Date: Dec 29th, 2026.
//==================================================================================================
/// The outlined button for any other action.
///
/// It is dimmed without a message.
pub fn get_quiet_button<'a, Message: Clone + 'a>(
    label: &'a str,
    on_press: Option<Message>,
) -> Button<'a, Message> {
    button(text(label).size(FORM_TEXT_SIZE).center())
        .style(get_quiet_button_style)
        .on_press_maybe(on_press)
}

//==================================================================================================
// Function Name: get_toggle_button
//   Description: Generate an outlined button that stays tinted while it is on.
//     Edit Date: Dec 29th, 2026.
//==================================================================================================
/// An outlined button that stays tinted while it is on.
pub fn get_toggle_button<'a, Message: Clone + 'a>(
    label: &'a str,
    is_on: bool,
    on_press: Message,
) -> Button<'a, Message> {
    button(text(label).size(FORM_TEXT_SIZE).center())
        .style(get_toggle_button_style(is_on))
        .on_press(on_press)
}

//==================================================================================================
// Function Name: get_header_button
//   Description: Generate a small button with a tooltip for the corner of a card.
//     Edit Date: Dec 29th, 2026.
//==================================================================================================
/// A small button with a tooltip for the corner of a card.
///
/// It is dimmed without a message.
pub fn get_header_button<'a, Message: Clone + 'a>(
    label: &'a str,
    tip: &'a str,
    on_press: Option<Message>,
) -> Element<'a, Message> {
    let button = button(text(label).size(HEADER_TEXT_SIZE))
        .padding(HEADER_PADDING)
        .style(get_quiet_button_style)
        .on_press_maybe(on_press);
    get_tip(button.into(), tip)
}

//==================================================================================================
// Function Name: get_delete_button
//   Description: Generate the button with a trash icon that deletes a row of a table.
//     Edit Date: Dec 3rd, 2026.
//==================================================================================================
/// The button with a trash icon that deletes a row of a table.
pub fn get_delete_button<'a, Message: Clone + 'a>(
    on_press: Message,
    width: f32,
) -> Element<'a, Message> {
    // Draw the Icon of the Lucide Font Centered on a Quiet Button==================================
    button(
        text(Icon::Trash2.unicode())
            .font(fonts::ICON)
            .size(FORM_TEXT_SIZE)
            .align_x(Alignment::Center),
    )
    .on_press(on_press)
    .width(Length::Fixed(width))
    .style(get_quiet_button_style)
    .into()
}

//==================================================================================================
// Function Name: get_reset_button
//   Description: Generate a card corner button that resets the values with a tooltip saying how.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// The reset button in the corner of a card.
///
/// After a reset it turns into an undo button with a tooltip of its own. In the other states it
/// shows `tip`.
pub fn get_reset_button<'a, Message: Clone + 'a>(
    kind: ResetKind,
    on_press: Message,
    tip: &'a str,
) -> Element<'a, Message> {
    match kind {
        ResetKind::Undo => get_undo_button(
            true,
            on_press,
            "Restore the values the card held before the reset.",
        ),
        ResetKind::Reset => get_corner_button(Icon::RotateCcw, Some(on_press), tip),
        ResetKind::Nothing => get_corner_button(Icon::RotateCcw, None, tip),
    }
}

//==================================================================================================
// Function Name: get_undo_button
//   Description: Generate the undo button with a tooltip for the corner of a card.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// The undo button in the corner of a card, dimmed when there is nothing to undo.
pub fn get_undo_button<'a, Message: Clone + 'a>(
    can_undo: bool,
    on_press: Message,
    tip: &'a str,
) -> Element<'a, Message> {
    get_corner_button(Icon::Undo2, can_undo.then_some(on_press), tip)
}

//==================================================================================================
// Function Name: get_corner_button
//   Description: Generate a flat icon button of the size of a card title with a tooltip below it.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_corner_button<'a, Message: Clone + 'a>(
    icon: Icon,
    on_press: Option<Message>,
    tip: &'a str,
) -> Element<'a, Message> {
    let icon_button = button(text(icon.unicode()).font(fonts::ICON).size(CARD_TITLE_SIZE))
        .style(button::text)
        .on_press_maybe(on_press);
    get_tip(icon_button.into(), tip)
}

//==================================================================================================
// Function Name: get_eye_switch
//   Description: Generate an eye icon with a switch for the corner of a card.
//     Edit Date: Oct 11th, 2026.
//==================================================================================================
/// An eye icon with a switch, which shows or hides something from the corner of a card.
pub fn get_eye_switch<'a, Message: Clone + 'a>(
    is_on: bool,
    on_toggle: impl Fn(bool) -> Message + 'a,
    tip: &'a str,
) -> Element<'a, Message> {
    // Define the Eye Icon and the Switch at the Size of the Card Title=============================
    let eye = text(Icon::Eye.unicode())
        .font(fonts::ICON)
        .size(CARD_TITLE_SIZE);
    let switch = toggler(is_on).size(CARD_TITLE_SIZE).on_toggle(on_toggle);
    let pair = row![eye, switch]
        .spacing(FORM_GAP)
        .align_y(Alignment::Center);

    // Show the Tooltip below the Pair==============================================================
    get_tip(pair.into(), tip)
}
