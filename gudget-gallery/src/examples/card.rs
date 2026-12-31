//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::{column, text};
use iced::{Element, Length};

// Import the Cards and the Buttons of Their Headers================================================
use gudget::button::{ResetKind, get_eye_switch, get_reset_button};
use gudget::card::{get_card, get_card_with_info_and_actions};
use gudget::form::{FORM_ROW_SPACING, FORM_TEXT_SIZE, get_form, get_read_only_group};
use gudget::help::get_info_icon;

//==================================================================================================
// State
//==================================================================================================
pub struct Example {
    // Define Whether the Row Is Shown==============================================================
    pub is_shown: bool,
}

impl Default for Example {
    //==============================================================================================
    // Default Structure
    //==============================================================================================
    fn default() -> Self {
        Self { is_shown: true }
    }
}

//==================================================================================================
// Messages
//==================================================================================================
#[derive(Debug, Clone)]
pub enum Message {
    // Define the Message for the Checkbox==========================================================
    ShownToggled(bool),

    // Define the Message for the Reset Button======================================================
    ResetPressed,
}

//==================================================================================================
// Implementation
//==================================================================================================
impl Example {
    pub fn update(&mut self, message: Message) {
        self.is_shown = match message {
            Message::ShownToggled(is_shown) => is_shown,
            Message::ResetPressed => true,
        };
    }

    pub fn view(&self) -> Element<'_, Message> {
        // Put an Explanation after the Title and an Action in Each Corner==========================
        let gear = get_card_with_info_and_actions(
            "Gear",
            get_info_icon("Gear", vec![String::from("A wheel with teeth.")]),
            get_reset_button(ResetKind::Reset, Message::ResetPressed, "Show every card."),
            get_eye_switch(self.is_shown, Message::ShownToggled, "Show the card below."),
            get_form(
                vec![
                    get_read_only_group("Teeth:", "18").into(),
                    get_read_only_group("Radius:", "48.000").into(),
                ],
                FORM_ROW_SPACING,
            ),
        );
        let wave = self.is_shown.then(|| {
            let content = text("A card with a title alone.").size(FORM_TEXT_SIZE);
            get_card("Wave", content.into()).width(Length::Fill)
        });
        column![gear.width(Length::Fill)]
            .push(wave)
            .spacing(FORM_ROW_SPACING * 2.0)
            .into()
    }
}
