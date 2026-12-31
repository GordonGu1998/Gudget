//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::{Row, Space, button, column, container, row, text};
use iced::{Alignment, Element, Length};

// Import the Icons=================================================================================
use lucide_icons::Icon;

// Import the Font of the Icons and the Shared Sizes================================================
use crate::fonts;
use crate::sizes::{NAV_BAR_HEIGHT, TOP_BAR_HEIGHT};

// Import the Styles of the Bars and Their Buttons==================================================
use crate::style::{BAR_INSET, BAR_SPACING, get_bar_style, get_nav_button_style};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Size of the Text and the Icon of a Tab and the Gap between Them=======================
const TAB_TEXT_SIZE: f32 = 16.0;
const TAB_GAP: f32 = 5.0;

// Define the Sizes of the Icon and the Label of a Sidebar Button===================================
const SIDE_ICON_SIZE: f32 = 22.0;
const SIDE_TEXT_SIZE: f32 = 12.0;

// Define the Gap between the Icon and the Label the Buttons and the Padding inside and around======
const SIDE_CONTENT_GAP: f32 = 4.0;
const SIDE_BUTTON_GAP: f32 = 6.0;
const SIDE_BUTTON_PADDING: f32 = 8.0;
const SIDE_BAR_PADDING: f32 = 6.0;

//==================================================================================================
// Function Name: get_nav_bar
//   Description: Generate the bar at the bottom choosing the main part of the program.
//     Edit Date: Dec 29th, 2026.
//==================================================================================================
/// The bar at the bottom of the window, which chooses the main part of the program.
///
/// Each item is a value, its icon and its label.
pub fn get_nav_bar<'a, Message, T>(
    items: &[(T, Icon, &'a str)],
    active: T,
    on_selected: fn(T) -> Message,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
    T: Copy + PartialEq + 'a,
{
    get_tab_bar(items, active, on_selected, NAV_BAR_HEIGHT)
}

//==================================================================================================
// Function Name: get_top_bar
//   Description: Generate the bar at the top choosing the domain of the page.
//     Edit Date: Dec 29th, 2026.
//==================================================================================================
/// The bar at the top of the window, which chooses the topic of the pages.
///
/// Each item is a value, its icon and its label.
pub fn get_top_bar<'a, Message, T>(
    items: &[(T, Icon, &'a str)],
    active: T,
    on_selected: fn(T) -> Message,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
    T: Copy + PartialEq + 'a,
{
    get_tab_bar(items, active, on_selected, TOP_BAR_HEIGHT)
}

//==================================================================================================
// Function Name: get_tab_bar
//   Description: Generate a bar of equal width tabs with one icon beside a label each.
//     Edit Date: Dec 29th, 2026.
//==================================================================================================
fn get_tab_bar<'a, Message, T>(
    items: &[(T, Icon, &'a str)],
    active: T,
    on_selected: fn(T) -> Message,
    height: f32,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
    T: Copy + PartialEq + 'a,
{
    // Define One Button per Tab Highlighting the Active One========================================
    let tabs = items.iter().map(|(id, icon, label)| {
        let content = row![
            text(icon.unicode()).font(fonts::ICON).size(TAB_TEXT_SIZE),
            text(*label).size(TAB_TEXT_SIZE),
        ]
        .spacing(TAB_GAP)
        .align_y(Alignment::Center);
        button(container(content).center(Length::Fill))
            .on_press(on_selected(*id))
            .padding(0)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(get_nav_button_style(*id == active))
            .into()
    });

    // Return the Tabs Inset from the Edges of Their Bar============================================
    container(Row::with_children(tabs).spacing(BAR_SPACING))
        .width(Length::Fill)
        .height(Length::Fixed(height))
        .padding(BAR_INSET)
        .style(get_bar_style)
        .into()
}

//==================================================================================================
// Function Name: get_side_bar
//   Description: Generate a sidebar listing the pages of a domain one icon over a label each.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// The sidebar, which chooses a page. Every icon stands over its label.
///
/// Each item is a value, its icon and its label.
pub fn get_side_bar<'a, Message, T>(
    items: &[(T, Icon, &'a str)],
    active: T,
    on_selected: fn(T) -> Message,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
    T: Copy + PartialEq + 'a,
{
    // Define One Button per Page Highlighting the Active One=======================================
    let buttons = items.iter().fold(
        column![].spacing(SIDE_BUTTON_GAP),
        |list, (id, icon, label)| {
            // Define the Icon over the Label=======================================================
            let content = column![
                text(icon.unicode()).font(fonts::ICON).size(SIDE_ICON_SIZE),
                text(*label).size(SIDE_TEXT_SIZE).align_x(Alignment::Center),
            ]
            .spacing(SIDE_CONTENT_GAP)
            .width(Length::Fill)
            .align_x(Alignment::Center);

            // Define the Button Which Selects the Page=============================================
            list.push(
                button(content)
                    .on_press(on_selected(*id))
                    .padding(SIDE_BUTTON_PADDING)
                    .width(Length::Fill)
                    .style(get_nav_button_style(*id == active)),
            )
        },
    );

    // Tell the Frame the Width of the Longest Label Since a Filling Button Has None of Its Own=====
    let longest = items
        .iter()
        .map(|(_, _, label)| fonts::get_text_width(label, SIDE_TEXT_SIZE, fonts::REGULAR))
        .fold(0.0, f32::max);
    let strut = Space::new().width(longest.ceil() + 2.0 * SIDE_BUTTON_PADDING);

    // Return the Buttons Centered in the Height of the Bar=========================================
    container(column![strut, buttons])
        .width(Length::Fill)
        .height(Length::Fill)
        .align_y(Alignment::Center)
        .padding(SIDE_BAR_PADDING)
        .style(get_bar_style)
        .into()
}
