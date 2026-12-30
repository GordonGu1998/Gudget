//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::{column, row};
use iced::{Alignment, Element};

// Import the Controls==============================================================================
use gudget::button::get_eye_switch;
use gudget::choice::{get_radio_group, get_switch};
use gudget::form::{FORM_GAP, get_checkbox};
use gudget::pill::get_segmented_pill;

//==================================================================================================
// Options
//==================================================================================================
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Detail {
    Coarse,
    Medium,
    Fine,
}

//==================================================================================================
// State
//==================================================================================================
pub struct Example {
    pub detail: Detail,
    pub has_grid: bool,
    pub is_moving: bool,
    pub is_3d: bool,
    pub is_shown: bool,
}

impl Default for Example {
    //==============================================================================================
    // Default Structure
    //==============================================================================================
    fn default() -> Self {
        Self {
            detail: Detail::Medium,
            has_grid: true,
            is_moving: true,
            is_3d: true,
            is_shown: true,
        }
    }
}

//==================================================================================================
// Messages
//==================================================================================================
#[derive(Debug, Clone)]
pub enum Message {
    DetailSelected(Detail),
    GridToggled(bool),
    MovingToggled(bool),
    ViewSelected(bool),
    ShownToggled(bool),
}

//==================================================================================================
// Implementation
//==================================================================================================
impl Example {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::DetailSelected(detail) => self.detail = detail,
            Message::GridToggled(has_grid) => self.has_grid = has_grid,
            Message::MovingToggled(is_moving) => self.is_moving = is_moving,
            Message::ViewSelected(is_3d) => self.is_3d = is_3d,
            Message::ShownToggled(is_shown) => self.is_shown = is_shown,
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let details = get_radio_group(
            &[
                (Detail::Coarse, "Coarse"),
                (Detail::Medium, "Medium"),
                (Detail::Fine, "Fine"),
            ],
            Some(self.detail),
            Message::DetailSelected,
        );
        let switches = column![
            get_checkbox("Grid", self.has_grid, Some(Message::GridToggled)),
            get_checkbox("Locked", true, None),
            get_switch("Animate", self.is_moving, Some(Message::MovingToggled)),
        ];
        let views = [(false, String::from("2D")), (true, String::from("3D"))];
        let others = column![
            get_segmented_pill(&views, self.is_3d, Message::ViewSelected),
            get_eye_switch(self.is_shown, Message::ShownToggled, "Show the card."),
        ]
        .spacing(FORM_GAP)
        .align_x(Alignment::Center);
        row![details, switches, others]
            .spacing(FORM_GAP * 2.0)
            .align_y(Alignment::Center)
            .into()
    }
}
