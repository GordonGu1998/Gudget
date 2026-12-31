//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::{button, column, container, row, rule, text};
use iced::{Alignment, Element, Length};

// Import the Card Floating above the Page==========================================================
use crate::popover::{Closing, Popover};

// Import the Shared Sizes==========================================================================
use crate::sizes::MENU_BAR_HEIGHT;

// Import the Style of the Bar and of the Open Menu=================================================
use crate::style::{
    BAR_INSET, get_bar_style, get_menu_item_style, get_menu_keys_style, get_menu_style,
    get_nav_button_style,
};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Text Size of the Titles and the Items=================================================
const MENU_TEXT_SIZE: f32 = 15.0;

// Define the Inset of a Title from the Edges of the Bar============================================
const TITLE_INSET: f32 = 2.0;

// Define the Padding beside the Text of a Title====================================================
const TITLE_PADDING: f32 = 12.0;

// Define the Width of the Items in an Open Menu====================================================
const ITEM_WIDTH: f32 = 17.0 * MENU_TEXT_SIZE;

// Define the Padding of an Item and the Gap between Its Label and Its Shortcut=====================
const ITEM_PADDING: [f32; 2] = [5.0, 10.0];
const ITEM_GAP: f32 = 12.0;

// Define the Padding of a Divider and Its Thickness================================================
const DIVIDER_PADDING: [f32; 2] = [4.0, 8.0];
const DIVIDER_THICKNESS: f32 = 1.0;

// Define the Padding between the Border of an Open Menu and Its Items==============================
const MENU_PADDING: f32 = 4.0;

//==================================================================================================
// State
//==================================================================================================
// Declare One Menu of the Bar======================================================================
/// One menu of the bar.
pub struct Menu<'a, Message> {
    // Define the Title Shown in the Bar============================================================
    /// The title in the bar.
    pub title: &'a str,

    // Define the Items from Top to Bottom==========================================================
    /// The items from top to bottom.
    pub items: Vec<MenuItem<'a, Message>>,
}

// Declare One Item of a Menu=======================================================================
/// One item of a menu.
pub struct MenuItem<'a, Message> {
    // Define the Label with the Text of the Shortcut the Program Handles===========================
    /// The text of the item.
    pub label: &'a str,

    // Define the Keyboard Shortcut to Show=========================================================
    /// The keyboard shortcut to show. The program handles the keys itself.
    pub keys: String,

    // Define the Message of the Item Dimmed without One============================================
    /// The message of the item, which is dimmed without one.
    pub on_press: Option<Message>,

    // Define Whether a Divider Stands above the Item===============================================
    /// Whether a divider stands above the item.
    pub has_divider: bool,
}

//==================================================================================================
// Function Name: get_menu_list
//   Description: Generate the items of an open menu with their shortcuts and dividers.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_menu_list<'a, Message: Clone + 'a>(
    items: Vec<MenuItem<'a, Message>>,
) -> Element<'a, Message> {
    let list = items.into_iter().fold(column![], |list, item| {
        // Define the Divider above the Item========================================================
        let divider = item
            .has_divider
            .then(|| container(rule::horizontal(DIVIDER_THICKNESS)).padding(DIVIDER_PADDING));

        // Define the Label on the Left and the Shortcut on the Right===============================
        let is_enabled = item.on_press.is_some();
        let content = row![
            text(item.label).size(MENU_TEXT_SIZE).width(Length::Fill),
            text(item.keys)
                .size(MENU_TEXT_SIZE)
                .style(get_menu_keys_style(is_enabled)),
        ]
        .spacing(ITEM_GAP)
        .align_y(Alignment::Center);

        // Define the Button Which Sends the Message================================================
        let button = button(content)
            .on_press_maybe(item.on_press)
            .width(Length::Fill)
            .padding(ITEM_PADDING)
            .style(get_menu_item_style);
        list.push(divider).push(button)
    });
    container(list.width(ITEM_WIDTH))
        .padding(MENU_PADDING)
        .style(get_menu_style)
        .into()
}

//==================================================================================================
// Function Name: get_menu_bar
//   Description: Generate the menu bar in the window for a system without a native one.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
/// The menu bar for Windows and Linux, where a program has no native one.
///
/// A menu closes with a chosen item, Escape or a click elsewhere.
pub fn get_menu_bar<'a, Message: Clone + 'static>(
    menus: Vec<Menu<'a, Message>>,
) -> Element<'a, Message> {
    let titles = menus.into_iter().fold(row![], |titles, menu| {
        let title = container(text(menu.title).size(MENU_TEXT_SIZE))
            .center_y(Length::Fill)
            .padding([0.0, TITLE_PADDING]);
        titles.push(Element::new(Popover::new(
            title.into(),
            get_menu_list(menu.items),
            |theme, status, is_open| get_nav_button_style(is_open)(theme, status),
            Closing::Menu,
        )))
    });
    container(titles)
        .width(Length::Fill)
        .height(MENU_BAR_HEIGHT)
        .padding([TITLE_INSET, BAR_INSET])
        .style(get_bar_style)
        .into()
}
