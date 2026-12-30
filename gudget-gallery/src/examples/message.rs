//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::{column, row, text};
use iced::{Alignment, Element};

// Import the Messages and the Tooltips=============================================================
use gudget::form::{FORM_GAP, FORM_TEXT_SIZE};
use gudget::help::{Severity, get_info_icon, get_inline_message, get_tip};

//==================================================================================================
// State
//==================================================================================================
#[derive(Default)]
pub struct Example;

//==================================================================================================
// Messages
//==================================================================================================
#[derive(Debug, Clone)]
pub enum Message {}

//==================================================================================================
// Implementation
//==================================================================================================
impl Example {
    pub fn update(&mut self, message: Message) {
        match message {}
    }

    pub fn view(&self) -> Element<'_, Message> {
        let warning = get_inline_message(
            Severity::Warning,
            String::from("The gear has few teeth."),
        );
        let danger = get_inline_message(
            Severity::Danger,
            String::from("The bore is larger than the gear."),
        );

        // Explain a Term When the Mouse Rests on It================================================
        let bore = row![
            text("Bore").size(FORM_TEXT_SIZE),
            get_info_icon("Bore", vec![String::from("The hole for the shaft.")]),
            get_tip(
                text("Rest the mouse here").size(FORM_TEXT_SIZE).into(),
                "A short tip for any widget.",
            ),
        ]
        .spacing(FORM_GAP)
        .align_y(Alignment::Center);
        column![warning, danger, bore].spacing(FORM_GAP).into()
    }
}
