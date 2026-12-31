//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::tooltip::Position;
use iced::widget::{Column, container, row, text, tooltip};
use iced::{Alignment, Element, Length, Theme};

// Import Icons from the Lucide Icons Library=======================================================
use lucide_icons::Icon;

// Import the Typeface of the Application===========================================================
use crate::fonts;

// Import the Shared Sizes==========================================================================
use crate::sizes::{FORM_GAP, FORM_TEXT_SIZE};

// Import the Card of an Open Menu==================================================================
use crate::style::get_menu_style;

//==================================================================================================
// Constants
//==================================================================================================
// Define the Widest Short Tooltip and the Widest Tooltip with a Title and Several Paragraphs=======
const TIP_WIDTH: f32 = FORM_TEXT_SIZE * 16.0;
const INFO_TIP_WIDTH: f32 = FORM_TEXT_SIZE * 24.0;

// Define the Font Size of the Text in a Tooltip and of the Message under a Form====================
const TIP_TEXT_SIZE: f32 = FORM_TEXT_SIZE * 0.8;
const MESSAGE_TEXT_SIZE: f32 = FORM_TEXT_SIZE * 0.85;

//==================================================================================================
// Options
//==================================================================================================
// Declare How Serious a Message under a Form Is====================================================
/// How serious a message is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    // Define a Problem That Makes the Result Invalid===============================================
    /// The input or the result is wrong. The message is red.
    Danger,

    // Define a Problem That Makes the Result Unreliable============================================
    /// The result may be unreliable. The message is orange.
    Warning,
}

//==================================================================================================
// Function Name: get_tip
//   Description: Show a short sentence in a tooltip below an element wrapped over several lines.
//     Edit Date: Oct 11th, 2026.
//==================================================================================================
/// Shows a short sentence below an element while the mouse is over it.
pub fn get_tip<'a, Message: 'a>(
    content: Element<'a, Message>,
    tip: &'a str,
) -> Element<'a, Message> {
    get_tip_at(content, tip, Position::Bottom)
}

//==================================================================================================
// Function Name: get_tip_at
//   Description: Show a short sentence in a tooltip on a given side of an element.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
/// Shows a short sentence on a chosen side of an element while the mouse is over it.
pub fn get_tip_at<'a, Message: 'a>(
    content: Element<'a, Message>,
    tip: &'a str,
    position: Position,
) -> Element<'a, Message> {
    let tip = container(text(tip).size(TIP_TEXT_SIZE))
        .padding(FORM_GAP)
        .max_width(TIP_WIDTH)
        .style(get_menu_style);

    tooltip(content, tip, position).into()
}

//==================================================================================================
// Function Name: get_info_icon
//   Description: Generate an information icon that explains a term in a tooltip.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
/// An information icon that explains a term with a title and paragraphs.
pub fn get_info_icon<'a, Message: 'a>(
    title: &'a str,
    paragraphs: Vec<String>,
) -> Element<'a, Message> {
    // Define the Icon at the Size of the Text of a Form Row========================================
    let icon = text(Icon::Info.unicode())
        .font(fonts::ICON)
        .size(FORM_TEXT_SIZE)
        .style(text::secondary);

    // Define the Title and the Paragraphs of the Tooltip===========================================
    let bold = fonts::BOLD;
    let mut body = Column::new().spacing(FORM_GAP * 0.5);
    body = body.push(text(title).size(TIP_TEXT_SIZE * 1.1).font(bold));
    for paragraph in paragraphs {
        body = body.push(text(paragraph).size(TIP_TEXT_SIZE));
    }
    let tip = container(body)
        .padding(FORM_GAP)
        .max_width(INFO_TIP_WIDTH)
        .style(get_menu_style);

    tooltip(icon, tip, Position::Bottom).into()
}

//==================================================================================================
// Function Name: get_inline_message
//   Description: Generate a message under a form with an icon in the severity color.
//     Edit Date: Oct 11th, 2026.
//==================================================================================================
/// A message under a form with an icon in the color of its severity.
pub fn get_inline_message<'a, Message: 'a>(
    severity: Severity,
    message: String,
) -> Element<'a, Message> {
    // Choose the Icon and the Color of the Severity from the Palette of the Theme==================
    let icon = match severity {
        Severity::Danger => Icon::CircleAlert,
        Severity::Warning => Icon::TriangleAlert,
    };
    let get_style = move |theme: &Theme| {
        let palette = theme.extended_palette();
        text::Style {
            color: Some(match severity {
                Severity::Danger => palette.danger.base.color,
                Severity::Warning => palette.warning.strong.color,
            }),
        }
    };

    // Define the Icon beside the Sentence Which Takes the Rest of the Width and Wraps==============
    let icon = text(icon.unicode())
        .font(fonts::ICON)
        .size(MESSAGE_TEXT_SIZE * 1.3)
        .style(get_style);
    let sentence = text(message)
        .size(MESSAGE_TEXT_SIZE)
        .width(Length::Fill)
        .style(get_style);

    row![icon, sentence]
        .spacing(FORM_GAP)
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .into()
}
