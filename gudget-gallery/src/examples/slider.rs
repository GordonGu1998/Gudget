//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::Element;

// Import the Rows of a Form and the Reading of Numbers=============================================
use gudget::entry::{get_unit_text, validate_float_range, validate_integer_input};
use gudget::form::{
    FORM_ROW_SPACING, FieldText, SliderScale, get_decimal_slider_group, get_form,
    get_integer_group, get_slider_group,
};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Fewest and the Most Teeth=============================================================
const TEETH_RANGE: (u32, u32) = (6, 60);

//==================================================================================================
// State
//==================================================================================================
pub struct Example {
    // Define the Level from the Lowest to the Highest==============================================
    pub level: u8,

    // Define the Opacity from 0 to 1===============================================================
    pub opacity: f64,

    // Define the Text in the Box of the Opacity====================================================
    pub opacity_text: String,

    // Define the Number of Teeth===================================================================
    pub teeth: u32,

    // Define the Text in the Box of the Teeth======================================================
    pub teeth_text: String,
}

impl Default for Example {
    //==============================================================================================
    // Default Structure
    //==============================================================================================
    fn default() -> Self {
        Self {
            level: 5,
            opacity: 0.65,
            opacity_text: String::from("0.650"),
            teeth: 18,
            teeth_text: String::from("18"),
        }
    }
}

//==================================================================================================
// Messages
//==================================================================================================
#[derive(Debug, Clone)]
pub enum Message {
    // Define the Message for the Slider of the Level===============================================
    LevelChanged(u8),

    // Define the Message for the Slider of the Opacity=============================================
    OpacityMoved(f64),

    // Define the Message for the Typed Opacity=====================================================
    OpacityChanged(String),

    // Define the Message for the Confirmed Opacity=================================================
    OpacitySubmitted,

    // Define the Message for the Typed Number of Teeth=============================================
    TeethChanged(String),

    // Define the Message for the Confirmed Number of Teeth=========================================
    TeethSubmitted,

    // Define the Message for the Buttons of the Stepper============================================
    TeethStepped(bool),
}

//==================================================================================================
// Implementation
//==================================================================================================
impl Example {
    pub fn update(&mut self, message: Message) {
        let (fewest, most) = TEETH_RANGE;
        match message {
            Message::LevelChanged(level) => self.level = level,
            Message::OpacityMoved(opacity) => {
                self.opacity = opacity;
                self.opacity_text = get_unit_text(opacity, 1.0);
            }
            Message::OpacityChanged(text) => self.opacity_text = text,
            Message::OpacitySubmitted => {
                (self.opacity, self.opacity_text) =
                    validate_float_range(&self.opacity_text, self.opacity, -0.001, 1.0);
            }
            Message::TeethChanged(text) => self.teeth_text = text,
            Message::TeethSubmitted => {
                (self.teeth, self.teeth_text) =
                    validate_integer_input(&self.teeth_text, self.teeth, fewest, most);
            }
            Message::TeethStepped(is_up) => {
                let teeth = if is_up { self.teeth + 1 } else { self.teeth - 1 };
                self.teeth = teeth.clamp(fewest, most);
                self.teeth_text = self.teeth.to_string();
            }
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let level = get_slider_group("Detail:", (1, 8), self.level, Message::LevelChanged);
        let opacity = get_decimal_slider_group(
            FieldText {
                label: "Opacity:",
                hint: "Float",
                value: &self.opacity_text,
            },
            SliderScale {
                lowest: 0.0,
                highest: 1.0,
                step: 0.01,
                value: self.opacity,
            },
            Message::OpacityMoved,
            Message::OpacityChanged,
            Message::OpacitySubmitted,
        );
        let teeth = get_integer_group(
            FieldText {
                label: "Teeth:",
                hint: "Integer",
                value: &self.teeth_text,
            },
            Message::TeethStepped(false),
            Message::TeethStepped(true),
            Message::TeethChanged,
            Message::TeethSubmitted,
        );
        get_form(
            vec![level.into(), opacity.into(), teeth.into()],
            FORM_ROW_SPACING,
        )
    }
}
