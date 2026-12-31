//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::Element;

// Import the Color Picker==========================================================================
use gudget::color::{ColorEvent, ColorPicker};
use gudget::form::{FORM_ROW_SPACING, FormRow, get_form};

//==================================================================================================
// State
//==================================================================================================
pub struct Example {
    // Define the Color of the Line=================================================================
    pub line: ColorPicker,
}

impl Default for Example {
    //==============================================================================================
    // Default Structure
    //==============================================================================================
    fn default() -> Self {
        Self {
            line: ColorPicker::new([37, 99, 235]),
        }
    }
}

//==================================================================================================
// Messages
//==================================================================================================
#[derive(Debug, Clone)]
pub enum Message {
    // Define the Message for the Color of the Line=================================================
    LineChanged(ColorEvent),
}

//==================================================================================================
// Implementation
//==================================================================================================
impl Example {
    pub fn update(&mut self, message: Message) {
        let Message::LineChanged(event) = message;
        self.line.update(event);
    }

    pub fn view(&self) -> Element<'_, Message> {
        let row = FormRow::new("Line Color:", self.line.get_view(Message::LineChanged));
        get_form(vec![row.into()], FORM_ROW_SPACING)
    }
}
