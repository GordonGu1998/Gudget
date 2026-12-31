//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::Length::Fill;
use iced::widget::scrollable::{Direction, Scrollbar};
use iced::widget::text::IntoFragment;
use iced::widget::{
    Column, Container, Space, column, container, opaque, row, rule, scrollable, text,
};
use iced::{Alignment, Element};

// Import the Typeface of the Titles================================================================
use crate::fonts;

// Import the Sizes of a Form=======================================================================
use crate::form::{FORM_GAP, FORM_TEXT_SIZE};

// Import the Shared Sizes==========================================================================
use crate::sizes::PLOT_CARD_PADDING;

// Import the Styles of the Card and the Scrollbars=================================================
use crate::style::{SCROLLBAR_WIDTH, get_card_style, get_divider_style, get_scrollbar_style};

// Import the Color of the Veil=====================================================================
use crate::theme::VEIL;

// Import the Measure of the Width a Header Needs===================================================
use crate::whole::Whole;

//==================================================================================================
// Constants
//==================================================================================================
// Define the Padding between the Border of a Titled Card and Its Content===========================
/// Padding between the border of a card and its content.
pub const CARD_PADDING: f32 = 24.0;

// Define the Gap between a Column of Cards and Its Scrollbar=======================================
const SCROLLBAR_GAP: f32 = 10.0;

// Define the Font Size of the Title of a Card======================================================
/// Text size of the title of a card.
pub const CARD_TITLE_SIZE: f32 = 22.0;

// Define the Spacing between the Title the Divider and the Content of a Card=======================
/// Gap between the title, the divider and the content of a card.
pub const CARD_TITLE_GAP: f32 = 14.0;

// Define the Size and the Gap of the Information Icon after the Title of a Card====================
const CARD_INFO_WIDTH: f32 = FORM_TEXT_SIZE;
const CARD_INFO_GAP: f32 = FORM_GAP * 0.5;

//==================================================================================================
// Function Name: get_card
//   Description: Generate a bordered card with a centered title and a divider above its content.
//     Edit Date: Dec 3rd, 2026.
//==================================================================================================
/// A card with a centered title and a divider above its content.
pub fn get_card<'a, Message: 'a>(
    title: impl IntoFragment<'a>,
    content: Element<'a, Message>,
) -> Container<'a, Message> {
    get_card_from_header(
        text(title).size(CARD_TITLE_SIZE).font(fonts::BOLD).into(),
        content,
    )
}

//==================================================================================================
// Function Name: get_card_with_actions
//   Description: Generate a card with an action in each top corner of its header.
//     Edit Date: Dec 3rd, 2026.
//==================================================================================================
/// A card with one control in each top corner.
///
/// Pass an empty `Space` for a corner without a control.
pub fn get_card_with_actions<'a, Message: 'a>(
    title: impl IntoFragment<'a>,
    leading: Element<'a, Message>,
    trailing: Element<'a, Message>,
    content: Element<'a, Message>,
) -> Container<'a, Message> {
    let title = text(title).size(CARD_TITLE_SIZE).font(fonts::BOLD);
    get_card_from_header(get_header(title.into(), leading, trailing), content)
}

//==================================================================================================
// Function Name: get_card_with_info_and_actions
//   Description: Generate a card with an information icon after the title and an action per corner.
//     Edit Date: Dec 3rd, 2026.
//==================================================================================================
/// A card with an information icon after its title and one control in each top corner.
///
/// Make the icon with [`get_info_icon`](crate::help::get_info_icon).
pub fn get_card_with_info_and_actions<'a, Message: 'a>(
    title: impl IntoFragment<'a>,
    info: Element<'a, Message>,
    leading: Element<'a, Message>,
    trailing: Element<'a, Message>,
    content: Element<'a, Message>,
) -> Container<'a, Message> {
    // Define the Title with the Icon after It and an Empty Cell before It to Keep It Centered======
    let cell = || Space::new().width(CARD_INFO_WIDTH);
    let title = row![
        cell(),
        text(title).size(CARD_TITLE_SIZE).font(fonts::BOLD),
        container(info).width(CARD_INFO_WIDTH)
    ]
    .spacing(CARD_INFO_GAP)
    .align_y(Alignment::Center);

    get_card_from_header(get_header(title.into(), leading, trailing), content)
}

//==================================================================================================
// Function Name: get_header
//   Description: Generate the header row of a title between an action in each top corner.
//     Edit Date: Oct 13th, 2026.
//==================================================================================================
fn get_header<'a, Message: 'a>(
    title: Element<'a, Message>,
    leading: Element<'a, Message>,
    trailing: Element<'a, Message>,
) -> Element<'a, Message> {
    let header = row![
        container(leading).width(Fill).align_x(Alignment::Start),
        title,
        container(trailing).width(Fill).align_x(Alignment::End),
    ]
    .align_y(Alignment::Center)
    .width(Fill);
    Whole::new_header(header).into()
}

//==================================================================================================
// Function Name: get_card_from_header
//   Description: Generate the bordered card around a header a divider and the content.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_card_from_header<'a, Message: 'a>(
    header: Element<'a, Message>,
    content: Element<'a, Message>,
) -> Container<'a, Message> {
    // Define the Header the Divider and the Content in One Column==================================
    let divider = rule::horizontal(1).style(get_divider_style);
    let body = column![header, divider, content]
        .spacing(CARD_TITLE_GAP)
        .width(Fill)
        .align_x(Alignment::Center);

    // Return the Bordered Card=====================================================================
    container(body).padding(CARD_PADDING).style(get_card_style)
}

//==================================================================================================
// Function Name: get_modal_card
//   Description: Place a card in the middle of the window over a veil that stops the mouse.
//     Edit Date: Dec 29th, 2026.
//==================================================================================================
/// Puts a card in the middle of the window over a dark veil.
///
/// The mouse reaches nothing behind the veil.
pub fn get_modal_card<'a, Message: 'a>(card: Container<'a, Message>) -> Element<'a, Message> {
    opaque(
        container(card)
            .center(Fill)
            .style(|_| container::Style::default().background(VEIL)),
    )
}

//==================================================================================================
// Function Name: get_plot_card
//   Description: Generate a bordered frame around a plot without a title of its own.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// A card without a title for a plot.
pub fn get_plot_card<'a, Message: 'a>(content: Element<'a, Message>) -> Container<'a, Message> {
    container(content)
        .padding(PLOT_CARD_PADDING)
        .style(get_card_style)
}

//==================================================================================================
// Function Name: get_centered
//   Description: Center a part of the card between two equal empty margins.
//     Edit Date: Oct 21st, 2026.
//==================================================================================================
/// Centers an element across the width of its card.
pub fn get_centered<'a, Message: 'a>(content: Element<'a, Message>) -> Element<'a, Message> {
    container(content).center_x(Fill).into()
}

//==================================================================================================
// Function Name: get_form_column
//   Description: Stack form cards in a column with a scrollbar for the overflowing inputs.
//     Edit Date: Dec 3rd, 2026.
//==================================================================================================
/// A column of cards that scrolls when it is taller than the page.
pub fn get_form_column<'a, Message: 'a>(cards: Vec<Element<'a, Message>>) -> Element<'a, Message> {
    scrollable(Column::with_children(cards).spacing(20).width(Fill))
        .direction(get_thin_scrollbar())
        .style(get_scrollbar_style)
        .into()
}

//==================================================================================================
// Function Name: get_thin_scrollbar
//   Description: Get the thin vertical scrollbar of a column of cards set apart from the cards.
//     Edit Date: Dec 3rd, 2026.
//==================================================================================================
/// The thin vertical scrollbar of a column of cards.
///
/// Use it with [`get_scrollbar_style`].
pub fn get_thin_scrollbar() -> Direction {
    Direction::Vertical(
        Scrollbar::new()
            .width(SCROLLBAR_WIDTH)
            .scroller_width(SCROLLBAR_WIDTH)
            .spacing(SCROLLBAR_GAP),
    )
}
