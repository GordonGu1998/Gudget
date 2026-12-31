//==================================================================================================
// Import
//==================================================================================================
// Import the Display Trait=========================================================================
use std::fmt::{self, Display};

// Import Components from the Iced Library==========================================================
use iced::Element;
use iced::widget::{column, text_editor};

// Import the Rows of a Form and the Reading of Numbers=============================================
use gudget::entry::{get_unit_text, validate_positive_float};
use gudget::form::{
    FORM_ROW_SPACING, FieldText, UnitChoice, get_float_group, get_float_group_unit, get_form,
    get_read_only_group, get_text_area,
};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Height of the Notes===================================================================
const NOTES_HEIGHT: f32 = 84.0;

//==================================================================================================
// Options
//==================================================================================================
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LengthUnit {
    // Define the Metric Unit=======================================================================
    Millimeter,

    // Define the Imperial Unit=====================================================================
    Inch,
}

impl LengthUnit {
    pub const ALL: [Self; 2] = [Self::Millimeter, Self::Inch];

    // Get the Size of the Unit in Meters===========================================================
    pub fn to_si(self) -> f64 {
        match self {
            Self::Millimeter => 1e-3,
            Self::Inch => 0.0254,
        }
    }
}

impl Display for LengthUnit {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Millimeter => "mm",
            Self::Inch => "in",
        })
    }
}

//==================================================================================================
// State
//==================================================================================================
pub struct Example {
    // Define the Text in the Box of the Name=======================================================
    pub name: String,

    // Store the Length in Meters and Show It in the Chosen Unit====================================
    pub length: f64,

    // Define the Text in the Box of the Length=====================================================
    pub length_text: String,

    // Define the Unit of the Length================================================================
    pub unit: LengthUnit,

    // Define the Text in the Area of the Notes=====================================================
    pub notes: text_editor::Content,
}

impl Default for Example {
    //==============================================================================================
    // Default Structure
    //==============================================================================================
    fn default() -> Self {
        Self {
            name: String::from("Wave 1"),
            length: 0.0125,
            length_text: String::from("12.500"),
            unit: LengthUnit::Millimeter,
            notes: text_editor::Content::with_text("Notes on this wave.\nEnter adds a line."),
        }
    }
}

//==================================================================================================
// Messages
//==================================================================================================
#[derive(Debug, Clone)]
pub enum Message {
    // Define the Message for the Typed Name========================================================
    NameChanged(String),

    // Define the Message for the Typed Length======================================================
    LengthChanged(String),

    // Define the Message for the Confirmed Length==================================================
    LengthSubmitted,

    // Define the Message for the Unit of the Length================================================
    UnitSelected(LengthUnit),

    // Define the Message for the Typed Notes=======================================================
    NotesEdited(text_editor::Action),

    // Define the Message for the Confirmed Name====================================================
    Submitted,
}

//==================================================================================================
// Implementation
//==================================================================================================
impl Example {
    pub fn update(&mut self, message: Message) {
        let unit = self.unit.to_si();
        match message {
            Message::NameChanged(text) => self.name = text,
            Message::LengthChanged(text) => self.length_text = text,

            // Go Back to the Last Number for a Text Which Is None==================================
            Message::LengthSubmitted => {
                (self.length, self.length_text) = validate_positive_float(
                    &self.length_text,
                    self.length,
                    |value| value * unit,
                    |value| value / unit,
                );
            }
            Message::UnitSelected(unit) => {
                self.unit = unit;
                self.length_text = get_unit_text(self.length, unit.to_si());
            }
            Message::NotesEdited(action) => self.notes.perform(action),
            Message::Submitted => {}
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let name = get_float_group(
            FieldText {
                label: "Name:",
                hint: "Text",
                value: &self.name,
            },
            Message::NameChanged,
            Message::Submitted,
        );
        let length = get_float_group_unit(
            FieldText {
                label: "Wave Length:",
                hint: "Float",
                value: &self.length_text,
            },
            Message::LengthChanged,
            Message::LengthSubmitted,
            UnitChoice {
                options: &LengthUnit::ALL[..],
                selected: Some(self.unit),
                on_selected: Message::UnitSelected,
            },
        );
        let speed = get_read_only_group("Speed:", "343.000");
        let rows = vec![name.into(), length.into(), speed.into()];
        let notes = get_text_area(&self.notes, "Notes", NOTES_HEIGHT, Message::NotesEdited);
        column![get_form(rows, FORM_ROW_SPACING), notes]
            .spacing(FORM_ROW_SPACING)
            .into()
    }
}
