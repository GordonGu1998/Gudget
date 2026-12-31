//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::{Column, container, radio, toggler};
use iced::{Alignment, Element, Length};

// Import the Shared Sizes==========================================================================
use crate::sizes::{FORM_ROW_HEIGHT, FORM_TEXT_SIZE};

// Import the Styles of the Controls from the Style Module==========================================
use crate::style::{get_radio_style, get_switch_style};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Size of the Circle of a Radio Button==================================================
const RADIO_SIZE: f32 = 18.0;

// Define the Height of a Switch====================================================================
const SWITCH_SIZE: f32 = 22.0;

// Define the Gap between a Control and Its Label===================================================
const LABEL_GAP: f32 = 10.0;

//==================================================================================================
// Function Name: get_radio_group
//   Description: Generate one radio button per option under each other to choose one of them.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// Radio buttons under each other, to choose one of a few options.
pub fn get_radio_group<'a, Message, T>(
    items: &[(T, &'a str)],
    selected: Option<T>,
    on_selected: fn(T) -> Message,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
    T: Copy + Eq,
{
    let buttons = items.iter().map(|(id, label)| {
        let button = radio(*label, *id, selected, on_selected)
            .size(RADIO_SIZE)
            .text_size(FORM_TEXT_SIZE)
            .spacing(LABEL_GAP)
            .style(get_radio_style);
        get_line(button.into())
    });
    Column::with_children(buttons).into()
}

//==================================================================================================
// Function Name: get_switch
//   Description: Generate a switch with a label which turns one thing on or off at once.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// A switch with a label, which turns something on or off at once.
///
/// It is dimmed without a message.
pub fn get_switch<'a, Message: 'a>(
    label: &'a str,
    is_on: bool,
    on_toggle: Option<fn(bool) -> Message>,
) -> Element<'a, Message> {
    // Dim the Switch When It Has No Message========================================================
    let switch = toggler(is_on)
        .label(label)
        .size(SWITCH_SIZE)
        .text_size(FORM_TEXT_SIZE)
        .spacing(LABEL_GAP)
        .on_toggle_maybe(on_toggle)
        .style(get_switch_style);
    get_line(switch.into())
}

//==================================================================================================
// Function Name: get_line
//   Description: Give a control the height of a form row.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_line<'a, Message: 'a>(control: Element<'a, Message>) -> Element<'a, Message> {
    container(control)
        .height(Length::Fixed(FORM_ROW_HEIGHT))
        .align_y(Alignment::Center)
        .into()
}
