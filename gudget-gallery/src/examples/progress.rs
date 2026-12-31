//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::Element;
use iced::widget::{column, row, text};

// Import the Bar and the Buttons===================================================================
use gudget::button::{get_primary_button, get_quiet_button};
use gudget::form::{FORM_GAP, FORM_TEXT_SIZE};
use gudget::progress::get_progress_bar;

//==================================================================================================
// Constants
//==================================================================================================
// Define the Number of Waves to Draw===============================================================
const NUM_WAVE: u32 = 20;

//==================================================================================================
// State
//==================================================================================================
pub struct Example {
    // Define the Number of Finished Steps==========================================================
    pub count: u32,
}

impl Default for Example {
    //==============================================================================================
    // Default Structure
    //==============================================================================================
    fn default() -> Self {
        Self { count: 13 }
    }
}

//==================================================================================================
// Messages
//==================================================================================================
#[derive(Debug, Clone)]
pub enum Message {
    // Define the Message for the Next Button=======================================================
    NextPressed,

    // Define the Message for the Restart Button====================================================
    RestartPressed,
}

//==================================================================================================
// Implementation
//==================================================================================================
impl Example {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::NextPressed => self.count = (self.count + 1).min(NUM_WAVE),
            Message::RestartPressed => self.count = 0,
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let label = format!("Wave {} of {NUM_WAVE}", self.count);
        let share = f64::from(self.count) / f64::from(NUM_WAVE);
        let next = (self.count < NUM_WAVE).then_some(Message::NextPressed);
        let buttons = row![
            get_primary_button("Next", next),
            get_quiet_button("Restart", Some(Message::RestartPressed)),
        ]
        .spacing(FORM_GAP);
        column![
            text(label).size(FORM_TEXT_SIZE),
            get_progress_bar(share),
            buttons,
        ]
        .spacing(FORM_GAP)
        .into()
    }
}
