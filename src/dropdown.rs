//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::text::Wrapping;
use iced::widget::{button, column, container, pick_list, scrollable, text};
use iced::{Element, Length, Padding};

// Import the Thin Scrollbar========================================================================
use crate::card::get_thin_scrollbar;

// Import the Card Floating above the Page==========================================================
use crate::popover::Popover;

// Import the Style of the Box and of the Open List=================================================
use crate::style::{
    get_closed_dropdown_style, get_field_button_style, get_list_item_style, get_menu_style,
    get_scrollbar_style,
};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Padding of an Option and the Padding between the Border of the List and Its Options===
const OPTION_PADDING: [f32; 2] = [5.0, 9.0];
const LIST_PADDING: f32 = 4.0;

//==================================================================================================
// Functions
//==================================================================================================
//==================================================================================================
// Function Name: get_dropdown
//   Description: Generate a dropdown whose list opens in the look of a menu.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
pub fn get_dropdown<'a, Message, T>(
    options: &'a [T],
    selected: Option<T>,
    on_selected: impl Fn(T) -> Message + 'a,
    (text_size, padding): (Option<f32>, Padding),
    handle: pick_list::Handle<iced::Font>,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
    T: ToString + PartialEq + Clone + 'a,
{
    // Define the Options with the Chosen One Tinted================================================
    let rows = options.iter().map(|option| {
        let mut label = text(option.to_string()).wrapping(Wrapping::None);
        if let Some(size) = text_size {
            label = label.size(size);
        }
        let is_chosen = selected.as_ref() == Some(option);
        button(label)
            .on_press(on_selected(option.clone()))
            .width(Length::Fill)
            .padding(OPTION_PADDING)
            .style(get_list_item_style(is_chosen))
            .into()
    });

    // Define the Card Which Scrolls Where the Window Is Too Low for It=============================
    let list = scrollable(column(rows).width(Length::Fill))
        .direction(get_thin_scrollbar())
        .style(get_scrollbar_style);
    let card = container(list)
        .width(Length::Fill)
        .padding(LIST_PADDING)
        .style(get_menu_style);

    // Define the Box as Wide as the Longest Option=================================================
    let mut closed = pick_list(options, selected, on_selected)
        .width(Length::Shrink)
        .padding(padding)
        .handle(handle)
        .style(get_closed_dropdown_style);
    if let Some(size) = text_size {
        closed = closed.text_size(size);
    }
    Element::new(Popover::new_list(
        closed.into(),
        card.into(),
        get_field_button_style,
    ))
}
