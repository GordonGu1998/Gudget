//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::text::{LineHeight, Shaping, Wrapping};
use iced::widget::tooltip::Position;
use iced::widget::{button, container, pick_list, row, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Pixels, border};

// Import Icons from the Lucide Icons Library=======================================================
use lucide_icons::Icon;

// Import the Icon Font=============================================================================
use crate::fonts;

// Import the Style of a Dropdown from the Style Module=============================================
use crate::style::get_dropdown_style;

// Import the Row of Equal Segments=================================================================
use crate::equal_row::EqualRow;

// Import the Tooltip from the Help Module==========================================================
use crate::help::get_tip_at;

//==================================================================================================
// Constants
//==================================================================================================
// Define the Size of the Text and the Narrowest Width and Padding of a Segment=====================
const PILL_TEXT_SIZE: f32 = 16.0;
pub const PILL_SEGMENT_WIDTH: f32 = 44.0;
const PILL_PADDING: f32 = 5.0;

// Define the Margin on Each Side of the Longest Label of a Pill====================================
const PILL_SIDE_PADDING: f32 = 10.0;

// Define the Radius of the Rounded Ends of the Pill================================================
const PILL_RADIUS: f32 = 14.0;

// Define the Height of a Line in a Chip with Several Notes in Text Sizes===========================
const NOTE_LINE_HEIGHT: f32 = 1.15;

//==================================================================================================
// Function Name: get_segmented_pill
//   Description: Generate a row of equal segments that fit the longest label of the pill.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
pub fn get_segmented_pill<'a, Message, T>(
    items: &[(T, String)],
    active: T,
    on_selected: fn(T) -> Message,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
    T: Copy + PartialEq + 'a,
{
    let last = items.len().saturating_sub(1);
    let segments = items.iter().enumerate().map(|(index, (id, label))| {
        // Round the Outer Corners of the First and the Last Segment Only===========================
        let radius = border::Radius {
            top_left: if index == 0 { PILL_RADIUS } else { 0.0 },
            bottom_left: if index == 0 { PILL_RADIUS } else { 0.0 },
            top_right: if index == last { PILL_RADIUS } else { 0.0 },
            bottom_right: if index == last { PILL_RADIUS } else { 0.0 },
        };
        let is_active = *id == active;
        button(
            text(label.clone())
                .size(PILL_TEXT_SIZE)
                .wrapping(Wrapping::None)
                .width(Length::Fill)
                .align_x(Alignment::Center),
        )
        .on_press(on_selected(*id))
        .width(Length::Fill)
        .padding([PILL_PADDING, PILL_SIDE_PADDING])
        .style(move |theme, status| {
            let base = if is_active {
                button::primary(theme, status)
            } else {
                button::secondary(theme, status)
            };
            button::Style {
                border: Border {
                    radius,
                    ..base.border
                },
                ..base
            }
        })
        .into()
    });
    EqualRow::new(segments.collect(), PILL_SEGMENT_WIDTH).into()
}

//==================================================================================================
// Function Name: get_corner_menu
//   Description: Generate a small dropdown for a choice floating in the corner of a plot.
//     Edit Date: Dec 29th, 2026.
//==================================================================================================
pub fn get_corner_menu<'a, Message, T>(
    options: &'a [T],
    selected: T,
    on_selected: impl Fn(T) -> Message + 'a,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
    T: ToString + PartialEq + Clone + 'a,
{
    // Mark the Menu with Arrows Up and Down========================================================
    let handle = pick_list::Handle::Static(pick_list::Icon {
        font: fonts::ICON,
        code_point: Icon::ChevronsUpDown.unicode(),
        size: Some(Pixels(PILL_TEXT_SIZE - 2.0)),
        line_height: LineHeight::default(),
        shaping: Shaping::Basic,
    });
    pick_list(options, Some(selected), on_selected)
        .width(Length::Shrink)
        .text_size(PILL_TEXT_SIZE)
        .padding([PILL_PADDING, PILL_PADDING * 2.0])
        .handle(handle)
        .style(get_dropdown_style)
        .into()
}

//==================================================================================================
// Function Name: get_pill_toggle
//   Description: Generate a pill toggle with a tooltip for a choice floating over a plot.
//     Edit Date: Oct 11th, 2026.
//==================================================================================================
pub fn get_pill_toggle<'a, Message: Clone + 'a>(
    label: &'a str,
    is_on: bool,
    tip: &'a str,
    on_press: Message,
) -> Element<'a, Message> {
    let button = button(text(label).size(PILL_TEXT_SIZE).align_x(Alignment::Center))
        .on_press(on_press)
        .padding([PILL_PADDING, PILL_PADDING * 2.0 + 3.0])
        .style(move |theme, status| {
            let base = if is_on {
                button::primary(theme, status)
            } else {
                button::secondary(theme, status)
            };
            button::Style {
                border: Border {
                    radius: border::Radius::from(PILL_RADIUS),
                    ..base.border
                },
                ..base
            }
        });
    get_tip_at(button.into(), tip, Position::Bottom)
}

//==================================================================================================
// Function Name: get_pill_icon_button
//   Description: Generate an icon button in the look of the pill floating over a plot.
//     Edit Date: Oct 11th, 2026.
//==================================================================================================
pub fn get_pill_icon_button<'a, Message: Clone + 'a>(
    icon: Icon,
    tip: &'a str,
    on_press: Message,
) -> Element<'a, Message> {
    let button = button(
        text(icon.unicode())
            .font(fonts::ICON)
            .size(PILL_TEXT_SIZE + 2.0)
            .width(Length::Fill)
            .align_x(Alignment::Center),
    )
    .on_press(on_press)
    .width(Length::Fixed(PILL_SEGMENT_WIDTH))
    .padding(PILL_PADDING)
    .style(|theme, status| {
        let base = button::secondary(theme, status);
        button::Style {
            border: Border {
                radius: border::Radius::from(PILL_RADIUS),
                ..base.border
            },
            ..base
        }
    });
    get_tip_at(button.into(), tip, Position::Top)
}

//==================================================================================================
// Function Name: get_color_swatch
//   Description: Generate a small filled square with rounded corners in a color.
//     Edit Date: Oct 11th, 2026.
//==================================================================================================
pub fn get_color_swatch<'a, Message: 'a>(color: [u8; 3], size: f32) -> Element<'a, Message> {
    container("")
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .style(move |_| container::Style {
            background: Some(Background::Color(Color::from_rgb8(
                color[0], color[1], color[2],
            ))),
            border: border::rounded(size * 0.3),
            ..container::Style::default()
        })
        .into()
}

//==================================================================================================
// Function Name: get_legend_chip
//   Description: Generate a chip that names a color of a plot with a swatch and a label.
//     Edit Date: Oct 11th, 2026.
//==================================================================================================
pub fn get_legend_chip<'a, Message: 'a>(color: [u8; 3], label: &str) -> Element<'a, Message> {
    get_chip(color, label, PILL_TEXT_SIZE, PILL_PADDING * 2.0 + 3.0)
}

//==================================================================================================
// Function Name: get_compact_legend_chip
//   Description: Generate a legend chip smaller in text and in side padding for crowded plots.
//     Edit Date: Oct 11th, 2026.
//==================================================================================================
pub fn get_compact_legend_chip<'a, Message: 'a>(
    color: [u8; 3],
    label: &str,
) -> Element<'a, Message> {
    get_chip(color, label, PILL_TEXT_SIZE * 0.875, PILL_PADDING * 1.6)
}

//==================================================================================================
// Function Name: get_chip_style
//   Description: Get the style of a chip in the secondary color of the theme.
//     Edit Date: Nov 20th, 2026.
//==================================================================================================
fn get_chip_style(theme: &iced::Theme) -> container::Style {
    let palette = theme.extended_palette().secondary.base;
    container::Style {
        background: Some(Background::Color(palette.color)),
        text_color: Some(palette.text),
        border: border::rounded(PILL_RADIUS),
        ..container::Style::default()
    }
}

//==================================================================================================
// Function Name: get_note_chip
//   Description: Generate a chip with a note and no swatch for a plot whose data is not raw.
//     Edit Date: Oct 12th, 2026.
//==================================================================================================
pub fn get_note_chip<'a, Message: 'a>(label: &str) -> Element<'a, Message> {
    container(text(label.to_string()).size(PILL_TEXT_SIZE))
        .padding([PILL_PADDING, PILL_PADDING * 2.0 + 3.0])
        .style(get_chip_style)
        .into()
}

//==================================================================================================
// Function Name: get_note_stack
//   Description: Generate one chip with a note on every line that fits below the smallest plot.
//     Edit Date: Dec 27th, 2026.
//==================================================================================================
pub fn get_note_stack<'a, Message: 'a>(notes: &[&str]) -> Element<'a, Message> {
    if let [note] = notes {
        return get_note_chip(note);
    }
    container(
        text(notes.join("\n"))
            .size(PILL_TEXT_SIZE)
            .line_height(NOTE_LINE_HEIGHT),
    )
    .padding([PILL_PADDING, PILL_PADDING * 2.0 + 3.0])
    .style(get_chip_style)
    .into()
}

//==================================================================================================
// Function Name: get_chip
//   Description: Generate the chip of a legend with a swatch and a label.
//     Edit Date: Oct 11th, 2026.
//==================================================================================================
fn get_chip<'a, Message: 'a>(
    color: [u8; 3],
    label: &str,
    text_size: f32,
    side_padding: f32,
) -> Element<'a, Message> {
    container(
        row![
            get_color_swatch(color, text_size),
            text(label.to_string()).size(text_size)
        ]
        .spacing(PILL_PADDING + 3.0)
        .align_y(Alignment::Center),
    )
    .padding([PILL_PADDING, side_padding])
    .style(get_chip_style)
    .into()
}
