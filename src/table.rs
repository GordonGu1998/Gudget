//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::{Column, Row, button, column, container, text};
use iced::{Alignment, Element, Length};

// Import the Buttons of the Table==================================================================
use crate::button::{get_delete_button, get_quiet_button};

// Import the Measure of the Width a Table Needs====================================================
use crate::whole::Whole;

// Import the Sizes of Cards and Forms==============================================================
use crate::card::{CARD_TITLE_GAP, get_centered};
use crate::sizes::{FORM_GAP, FORM_ROW_HEIGHT, FORM_ROW_SPACING, FORM_TEXT_SIZE};

// Import the Style of the Number of a Row==========================================================
use crate::style::get_toggle_button_style;

//==================================================================================================
// Constants
//==================================================================================================
// Define the Width of the Number and of the Delete Button of a Row=================================
const NUMBER_WIDTH: f32 = FORM_TEXT_SIZE * 2.2;

//==================================================================================================
// State
//==================================================================================================
// Declare the Title and the Width of a Column======================================================
/// A column of a table.
#[derive(Debug, Clone)]
pub struct TableColumn {
    // Define the Title above the Column============================================================
    /// The title above the column.
    pub title: String,

    // Define the Width of the Column===============================================================
    /// The width of the column.
    pub width: f32,
}

// Declare One Row with a Cell per Column===========================================================
/// One row of a table.
pub struct TableRow<'a, Message> {
    // Define the Cells in the Order of the Columns=================================================
    /// One cell per column, from left to right.
    pub cells: Vec<Element<'a, Message>>,

    // Define Whether the Row Is Selected and the Message of a Click on Its Number==================
    /// Whether the number of the row is tinted.
    pub is_selected: bool,

    // Define the Message of a Click on the Number of the Row=======================================
    /// The message of a click on the number of the row.
    pub on_pressed: Message,

    // Define the Message of the Delete Button======================================================
    /// The message of the delete button of the row.
    pub on_deleted: Message,
}

//==================================================================================================
// Function Name: get_numbered_table
//   Description: Generate a table of numbered rows with a delete button each and Add below.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
/// A table with numbered rows, a delete button for each and an Add button below.
pub fn get_numbered_table<'a, Message: Clone + 'a>(
    columns: &[TableColumn],
    rows: Vec<TableRow<'a, Message>>,
    on_added: Message,
) -> Element<'a, Message> {
    // Define the Header with Each Title Centered over Its Column===================================
    let title = |content: String, width: f32| {
        text(content)
            .size(FORM_TEXT_SIZE)
            .width(Length::Fixed(width))
            .align_x(Alignment::Center)
    };
    let header = columns
        .iter()
        .fold(
            Row::new().push(title(String::from("#"), NUMBER_WIDTH)),
            |header, column| header.push(title(column.title.clone(), column.width)),
        )
        .push(title(String::new(), NUMBER_WIDTH));

    // Define One Line per Row Its Number Its Cells and the Delete Button===========================
    let lines = rows.into_iter().enumerate().map(|(index, row)| {
        let number = button(
            text(index + 1)
                .size(FORM_TEXT_SIZE)
                .align_x(Alignment::Center),
        )
        .on_press(row.on_pressed)
        .width(Length::Fixed(NUMBER_WIDTH))
        .style(get_toggle_button_style(row.is_selected));
        let cells = columns.iter().zip(row.cells).map(|(column, cell)| {
            container(cell)
                .width(Length::Fixed(column.width))
                .align_x(Alignment::Center)
                .into()
        });
        Row::new()
            .push(number)
            .extend(cells)
            .push(get_delete_button(row.on_deleted, NUMBER_WIDTH))
    });

    // Give the Header and Every Line the Height of a Form Row======================================
    let table = std::iter::once(header).chain(lines).fold(
        Column::new().spacing(FORM_ROW_SPACING),
        |table, line| {
            table.push(
                line.spacing(FORM_GAP)
                    .height(Length::Fixed(FORM_ROW_HEIGHT))
                    .align_y(Alignment::Center),
            )
        },
    );

    // Center the Table and the Button Adding a Row=================================================
    column![
        Element::from(Whole::new(get_centered(table.into()))),
        get_centered(get_quiet_button("Add", Some(on_added)).into()),
    ]
    .spacing(CARD_TITLE_GAP)
    .width(Length::Fill)
    .into()
}
