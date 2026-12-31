//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::Length::{Fill, FillPortion};
use iced::advanced::widget::operate;
use iced::widget::{Column, Space, column, container, row, scrollable};
use iced::{Alignment, Element, Task};

// Import the Cards=================================================================================
use crate::card::get_card;

// Import the Question to the Box with the Cursor===================================================
use crate::focus::Confirm;

// Import the Layer That Moves between the Text Boxes===============================================
use crate::key_layer::KeyLayer;

// Import the Widget Placing Two Parts Side by Side=================================================
use crate::page_row::{PageRow, Split};

// Import the Shared Sizes==========================================================================
use crate::sizes::{CARD_SPACING, PAGE_PADDING};

// Import the Style of the Scrollbars===============================================================
use crate::style::{get_scrollbar_style, get_thin_scrollbar};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Width Portions of a Small Card Alone on a Page and of the Margins around It===========
const SINGLE_CARD_PORTION: u16 = 3;
const SINGLE_MARGIN_PORTION: u16 = 2;

// Define the Width Portion of Each Margin beside a Page of Centered Cards==========================
const CENTERED_MARGIN_PORTION: u16 = 1;

//==================================================================================================
// State
//==================================================================================================
// Declare the Parts of the Window around a Page====================================================
/// The parts of a window. Every bar is optional.
pub struct Frame<'a, Message> {
    // Define the Menu Bar for a System without a Native One========================================
    /// The menu bar at the top.
    pub menu_bar: Option<Element<'a, Message>>,

    // Define the Bar Choosing the Domain===========================================================
    /// The bar below it, which chooses the topic of the pages.
    pub top_bar: Option<Element<'a, Message>>,

    // Define the Sidebar Choosing the Page of the Domain===========================================
    /// The sidebar on the left, which chooses the page.
    pub side_bar: Option<Element<'a, Message>>,

    // Define the Page==============================================================================
    /// The page.
    pub page: Element<'a, Message>,

    // Define the Bar Choosing the Main Part of the Program=========================================
    /// The bar at the bottom, which chooses the main part of the program.
    pub nav_bar: Option<Element<'a, Message>>,
}

//==================================================================================================
// Function Name: get_frame
//   Description: Join the bars into one frame around the page.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
/// Puts the bars around the page.
///
/// The user confirms a changed text with Enter, with a press elsewhere or with the Tab key, which
/// also moves to the next text box, and Shift with Tab to the one before. Escape brings the text
/// confirmed last back.
///
/// A box with `on_submit` shows what became of its text. It is amber with a return sign until the
/// text is confirmed, then green with a check mark for a second. A text the program does not keep
/// turns the box red with a short reason under it. A box with room for its text only shows the
/// border.
pub fn get_frame<'a, Message: Clone + 'static>(frame: Frame<'a, Message>) -> Element<'a, Message> {
    let Frame {
        menu_bar,
        top_bar,
        side_bar,
        page,
        nav_bar,
    } = frame;

    // Place the Sidebar on the Left of the Page====================================================
    let page = container(page).width(Fill).height(Fill);
    let body = match side_bar {
        Some(side_bar) => PageRow::new(Split::SideBar, side_bar, page).into(),
        None => Element::from(page),
    };

    // Place the Bars above and below the Page======================================================
    let window = column![]
        .push(menu_bar)
        .push(top_bar)
        .push(body)
        .push(nav_bar)
        .width(Fill)
        .height(Fill);

    // Let the Tab Key Move between the Text Boxes==================================================
    KeyLayer::covered(window.into(), false).into()
}

//==================================================================================================
// Function Name: get_page_row
//   Description: Place a form card and a plot card side by side with equal gaps.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// A page with a form on the left and a plot on the right.
pub fn get_page_row<'a, Message: 'a>(
    form: Element<'a, Message>,
    plot: Element<'a, Message>,
) -> Element<'a, Message> {
    PageRow::new(Split::Form, form, plot).into()
}

//==================================================================================================
// Function Name: get_centered_page
//   Description: Place a column of cards between equal margins and equal zones above and below.
//     Edit Date: Dec 3rd, 2026.
//==================================================================================================
/// A page with a column of cards in the middle.
///
/// The cards take `width_portion` parts of the width, and each margin takes one.
pub fn get_centered_page<'a, Message: 'a>(
    cards: Column<'a, Message>,
    width_portion: u16,
) -> Element<'a, Message> {
    // Define the Cards between Two Equal Margins===================================================
    let body = row![
        Space::new().width(FillPortion(CENTERED_MARGIN_PORTION)),
        cards.width(FillPortion(width_portion)),
        Space::new().width(FillPortion(CENTERED_MARGIN_PORTION)),
    ]
    .spacing(CARD_SPACING)
    .width(Fill);

    // Center the Cards Vertically between Equal Zones==============================================
    let content = column![
        Space::new().height(FillPortion(1)),
        scrollable(body)
            .direction(get_thin_scrollbar())
            .style(get_scrollbar_style),
        Space::new().height(FillPortion(1)),
    ]
    .padding(PAGE_PADDING)
    .width(Fill)
    .height(Fill);

    // Return the Layout============================================================================
    container(content).width(Fill).height(Fill).into()
}

//==================================================================================================
// Function Name: get_single_card_page
//   Description: Place one small card alone in the middle of a page centered vertically.
//     Edit Date: Oct 11th, 2026.
//==================================================================================================
/// A page with a single small card in the middle.
pub fn get_single_card_page<'a, Message: 'a>(
    title: &'a str,
    content: Element<'a, Message>,
) -> Element<'a, Message> {
    // Define the Card between Two Equal Margins====================================================
    let card = row![
        Space::new().width(FillPortion(SINGLE_MARGIN_PORTION)),
        get_card(title, content).width(FillPortion(SINGLE_CARD_PORTION)),
        Space::new().width(FillPortion(SINGLE_MARGIN_PORTION)),
    ]
    .spacing(CARD_SPACING)
    .padding(PAGE_PADDING)
    .width(Fill);

    // Return the Card Centered Vertically==========================================================
    container(card)
        .width(Fill)
        .height(Fill)
        .align_y(Alignment::Center)
        .into()
}

//==================================================================================================
// Function Name: confirm_text
//   Description: Get the task which confirms the text of the box with the cursor.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// Confirms the number the user is still typing, as Enter does.
///
/// Return it before saving or running from a menu or a shortcut, where the user may never leave
/// the box: `confirm_text().chain(Task::done(Message::Save))`. It does nothing without a changed
/// text. The window has to come from [`get_frame`] or
/// [`get_dialog_layers`](crate::dialog::get_dialog_layers), and `Message` is the type of its
/// messages there.
pub fn confirm_text<Message: Clone + Send + 'static>() -> Task<Message> {
    operate(Confirm { messages: None }).then(|messages: Vec<Message>| {
        messages.into_iter().fold(Task::none(), |task, message| {
            task.chain(Task::done(message))
        })
    })
}
