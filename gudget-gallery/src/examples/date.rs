//==================================================================================================
// Import
//==================================================================================================
// Import the Time of the System====================================================================
use std::time::{SystemTime, UNIX_EPOCH};

// Import Components from the Iced Library==========================================================
use iced::Element;

// Import the Dates=================================================================================
use gudget::date::{Date, DateEvent, DatePicker};
use gudget::form::{FORM_ROW_SPACING, FormRow, get_form, get_read_only_group};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Number of Seconds in a Day============================================================
const SECONDS_IN_DAY: u64 = 86_400;

//==================================================================================================
// State
//==================================================================================================
pub struct Example {
    // Define the First Day=========================================================================
    pub start: DatePicker,

    // Define the Last Day==========================================================================
    pub end: DatePicker,

    // Define the Number of Days between Them=======================================================
    pub length: String,
}

impl Default for Example {
    //==============================================================================================
    // Default Structure
    //==============================================================================================
    fn default() -> Self {
        let seconds = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |time| time.as_secs());
        let today = Date::from_unix_days((seconds / SECONDS_IN_DAY) as i64);
        Self {
            start: DatePicker::new(Some(today), today),
            end: DatePicker::new(None, today).starting_on_monday(),
            length: String::new(),
        }
    }
}

//==================================================================================================
// Messages
//==================================================================================================
#[derive(Debug, Clone)]
pub enum Message {
    // Define the Message for the First Day=========================================================
    StartChanged(DateEvent),

    // Define the Message for the Last Day==========================================================
    EndChanged(DateEvent),
}

//==================================================================================================
// Implementation
//==================================================================================================
impl Example {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::StartChanged(event) => self.start.update(event),
            Message::EndChanged(event) => self.end.update(event),
        }

        // Count the Days between the Two Dates=====================================================
        let days = [&self.start, &self.end].map(|picker| picker.get_date().map(Date::to_unix_days));
        if let [Some(start), Some(end)] = days {
            self.length = (end - start).to_string();
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let start = FormRow::new("Start:", self.start.get_view(Message::StartChanged));
        let end = FormRow::new("End:", self.end.get_view(Message::EndChanged));
        let length = get_read_only_group("Days:", &self.length);
        get_form(
            vec![start.into(), end.into(), length.into()],
            FORM_ROW_SPACING,
        )
    }
}
