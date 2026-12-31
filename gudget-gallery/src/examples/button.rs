//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::{column, row, text};
use iced::{Alignment, Element};

// Import the Buttons===============================================================================
use gudget::Icon;
use gudget::button::{get_primary_button, get_quiet_button, get_toggle_button};
use gudget::form::{FORM_GAP, FORM_TEXT_SIZE};
use gudget::pill::get_pill_icon_button;
use gudget::style::get_accent_text_style;

//==================================================================================================
// State
//==================================================================================================
#[derive(Default)]
pub struct Example {
    // Define the Number of Items===================================================================
    pub count: u32,

    // Define Whether the Grid Is On================================================================
    pub has_grid: bool,
}

//==================================================================================================
// Messages
//==================================================================================================
#[derive(Debug, Clone)]
pub enum Message {
    // Define the Message for the Add Button========================================================
    AddPressed,

    // Define the Message for the Clear Button======================================================
    ClearPressed,

    // Define the Message for the Grid Button=======================================================
    GridPressed,
}

//==================================================================================================
// Implementation
//==================================================================================================
impl Example {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::AddPressed => self.count += 1,
            Message::ClearPressed => self.count = 0,
            Message::GridPressed => self.has_grid = !self.has_grid,
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        // Dim a Button by Giving It No Message=====================================================
        let clear = (self.count > 0).then_some(Message::ClearPressed);
        let buttons = row![
            get_primary_button("Add", Some(Message::AddPressed)),
            get_primary_button("Waiting", None),
            get_quiet_button("Clear", clear),
            get_toggle_button("Grid", self.has_grid, Message::GridPressed),
            get_pill_icon_button(Icon::Plus, "Add one more.", Message::AddPressed),
        ]
        .spacing(FORM_GAP)
        .align_y(Alignment::Center)
        .wrap();
        let count = text(format!("Pressed: {}", self.count)).size(FORM_TEXT_SIZE)
            .style(get_accent_text_style);
        column![buttons, count].spacing(FORM_GAP).into()
    }
}
