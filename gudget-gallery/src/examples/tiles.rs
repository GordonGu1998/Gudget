//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::Element;
use iced::widget::text;

// Import the Tiles and the Icons===================================================================
use gudget::theme::ThemeOption;
use gudget::tile::get_tile_selector;
use gudget::{Icon, fonts};

//==================================================================================================
// State
//==================================================================================================
pub struct Example {
    // Define the Chosen Theme======================================================================
    pub theme: ThemeOption,
}

impl Default for Example {
    //==============================================================================================
    // Default Structure
    //==============================================================================================
    fn default() -> Self {
        Self {
            theme: ThemeOption::System,
        }
    }
}

//==================================================================================================
// Messages
//==================================================================================================
#[derive(Debug, Clone)]
pub enum Message {
    // Define the Message for the Theme=============================================================
    ThemeSelected(ThemeOption),
}

//==================================================================================================
// Implementation
//==================================================================================================
impl Example {
    pub fn update(&mut self, message: Message) {
        let Message::ThemeSelected(theme) = message;
        self.theme = theme;
    }

    // Choose the Theme of the Whole Window=========================================================
    pub fn view(&self) -> Element<'_, Message> {
        let picture = |icon: Icon| text(icon.unicode()).font(fonts::ICON).size(34).into();
        get_tile_selector(
            vec![
                (ThemeOption::Light, picture(Icon::Sun), "Light"),
                (ThemeOption::Dark, picture(Icon::Moon), "Dark"),
                (ThemeOption::System, picture(Icon::Monitor), "System"),
            ],
            self.theme,
            Message::ThemeSelected,
        )
    }
}
