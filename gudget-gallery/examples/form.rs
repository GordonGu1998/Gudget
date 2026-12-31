//==================================================================================================
// Import
//==================================================================================================
// Import the Display Trait=========================================================================
use std::fmt::{self, Display};

// Import Components from the Iced Library==========================================================
use iced::widget::center;
use iced::{Element, theme::Mode};

// Import the Theme the Window the Card and the Rows of a Form======================================
use gudget::card::get_card;
use gudget::entry::{get_unit_text, validate_positive_float};
use gudget::fonts;
use gudget::form::{
    FORM_ROW_SPACING, FieldText, UnitChoice, get_dropdown_group, get_float_group_unit, get_form,
    get_slider_group,
};
use gudget::page::{Frame, get_frame};
use gudget::theme::{ThemeOption, get_window_style};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Materials to Choose From==============================================================
const MATERIALS: [&str; 3] = ["Steel", "Titanium", "Bronze"];

//==================================================================================================
// Options
//==================================================================================================
#[derive(Debug, Clone, Copy, PartialEq)]
enum LengthUnit {
    Millimeter,
    Inch,
}

impl LengthUnit {
    const ALL: [Self; 2] = [Self::Millimeter, Self::Inch];

    // Get the Size of the Unit in Meters===========================================================
    fn to_si(self) -> f64 {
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
struct App {
    length: f64,
    length_text: String,
    unit: LengthUnit,
    material: &'static str,
    detail: u8,
}

impl Default for App {
    //==============================================================================================
    // Default Structure
    //==============================================================================================
    fn default() -> Self {
        Self {
            length: 0.025,
            length_text: String::from("25.000"),
            unit: LengthUnit::Millimeter,
            material: "Steel",
            detail: 3,
        }
    }
}

//==================================================================================================
// Messages
//==================================================================================================
#[derive(Debug, Clone)]
enum Message {
    LengthChanged(String),
    LengthSubmitted,
    UnitSelected(LengthUnit),
    MaterialSelected(&'static str),
    DetailChanged(u8),
}

//==================================================================================================
// Implementation
//==================================================================================================
impl App {
    fn update(&mut self, message: Message) {
        let unit = self.unit.to_si();
        match message {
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
            Message::MaterialSelected(material) => self.material = material,
            Message::DetailChanged(detail) => self.detail = detail,
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let length = get_float_group_unit(
            FieldText {
                label: "Length:",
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
        let material = get_dropdown_group(
            "Material:",
            &MATERIALS[..],
            Some(self.material),
            Message::MaterialSelected,
        );
        let detail = get_slider_group("Detail:", (1, 8), self.detail, Message::DetailChanged);
        let rows = vec![length.into(), material.into(), detail.into()];
        let form = get_form(rows, FORM_ROW_SPACING);

        // Let the Window Confirm a Number Which the User Leaves without the Enter Key==============
        get_frame(Frame {
            menu_bar: None,
            top_bar: None,
            side_bar: None,
            page: center(get_card("Part", form)).into(),
            nav_bar: None,
        })
    }
}

//==================================================================================================
// Function Name: main
//   Description: Open a window with a form.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn main() -> iced::Result {
    let app = iced::application(App::default, App::update, App::view)
        .default_font(fonts::REGULAR)
        .theme(|_: &App| ThemeOption::Light.resolve(Mode::None))
        .style(|_: &App, theme| get_window_style(theme));
    fonts::BYTES
        .iter()
        .fold(app, |app, bytes| app.font(*bytes))
        .run()
}
