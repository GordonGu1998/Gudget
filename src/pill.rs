//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::text::{LineHeight, Shaping, Wrapping};
use iced::widget::tooltip::Position;
use iced::widget::{button, container, pick_list, row, text};
use iced::{Alignment, Background, Color, Element, Length, Pixels, border};

// Import Icons from the Lucide Icons Library=======================================================
use lucide_icons::Icon;

// Import the Icon Font=============================================================================
use crate::fonts;

// Import the Dropdown==============================================================================
use crate::dropdown::get_dropdown;

// Import the Styles of the Controls from the Style Module==========================================
use crate::style::{TRACK_PADDING, get_float_button_style, get_segment_style, get_track_style};

// Import the Row of Equal Segments=================================================================
use crate::equal_row::EqualRow;

// Import the Tooltip from the Help Module==========================================================
use crate::help::get_tip_at;

//==================================================================================================
// Constants
//==================================================================================================
// Define the Size of the Text and the Narrowest Width and Padding of a Segment=====================
const PILL_TEXT_SIZE: f32 = 16.0;
// Define the Width of the Narrowest Segment of a Switch--------------------------------------------
/// Width of the narrowest segment of a switch.
pub const PILL_SEGMENT_WIDTH: f32 = 44.0;
const PILL_PADDING: f32 = 5.0;

// Define the Margin on Each Side of the Longest Label of a Pill====================================
const PILL_SIDE_PADDING: f32 = 10.0;

// Define the Radius of the Rounded Ends of a Chip==================================================
const PILL_RADIUS: f32 = 14.0;

// Define the Height of a Line in a Chip with Several Notes in Text Sizes===========================
const NOTE_LINE_HEIGHT: f32 = 1.15;

//==================================================================================================
// Function Name: get_segmented_pill
//   Description: Generate a row of equal segments that fit the longest label of the pill.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// A switch with two or more segments of equal width, such as 2D and 3D.
///
/// The segments fit the longest label.
pub fn get_segmented_pill<'a, Message, T>(
    items: &[(T, String)],
    active: T,
    on_selected: fn(T) -> Message,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
    T: Copy + PartialEq + 'a,
{
    let segments = items.iter().map(|(id, label)| {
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
        .padding([PILL_PADDING - TRACK_PADDING, PILL_SIDE_PADDING])
        .style(get_segment_style(is_active))
        .into()
    });
    container(EqualRow::new(segments.collect(), PILL_SEGMENT_WIDTH))
        .padding(TRACK_PADDING)
        .style(get_track_style)
        .into()
}

//==================================================================================================
// Function Name: get_corner_menu
//   Description: Generate a small dropdown for a choice floating in the corner of a plot.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
/// A small dropdown for the corner of a plot.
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
    let look = (
        Some(PILL_TEXT_SIZE),
        [PILL_PADDING, PILL_PADDING * 2.0].into(),
    );
    get_dropdown(options, Some(selected), on_selected, look, handle)
}

//==================================================================================================
// Function Name: get_pill_toggle
//   Description: Generate a pill toggle with a tooltip for a choice floating over a plot.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// A button over a plot that stays tinted while it is on.
pub fn get_pill_toggle<'a, Message: Clone + 'a>(
    label: &'a str,
    is_on: bool,
    tip: &'a str,
    on_press: Message,
) -> Element<'a, Message> {
    let button = button(text(label).size(PILL_TEXT_SIZE).align_x(Alignment::Center))
        .on_press(on_press)
        .padding([PILL_PADDING, PILL_PADDING * 2.0 + 3.0])
        .style(get_float_button_style(is_on));
    get_tip_at(button.into(), tip, Position::Bottom)
}

//==================================================================================================
// Function Name: get_pill_icon_button
//   Description: Generate an icon button in the look of the pill floating over a plot.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// A button over a plot with an icon and a tooltip.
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
    .style(get_float_button_style(false));
    get_tip_at(button.into(), tip, Position::Top)
}

//==================================================================================================
// Function Name: get_color_swatch
//   Description: Generate a small filled square with rounded corners in a color.
//     Edit Date: Oct 11th, 2026.
//==================================================================================================
/// A small square in a color, given as red, green and blue.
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
/// A label over a plot that names one of its colors.
pub fn get_legend_chip<'a, Message: 'a>(color: [u8; 3], label: &str) -> Element<'a, Message> {
    get_chip(color, label, PILL_TEXT_SIZE, PILL_PADDING * 2.0 + 3.0)
}

//==================================================================================================
// Function Name: get_compact_legend_chip
//   Description: Generate a legend chip smaller in text and in side padding for crowded plots.
//     Edit Date: Oct 11th, 2026.
//==================================================================================================
/// A smaller legend label for a crowded plot.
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
/// A label over a plot with a short note.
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
/// A label over a plot with one note per line.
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
