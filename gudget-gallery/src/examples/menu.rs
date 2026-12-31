//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::{Element, border};
use iced::widget::{center, column, container, text};

// Import the Menu Bar==============================================================================
use gudget::menu::{Menu, MenuItem, get_menu_bar};
use gudget::theme::get_window_color;

//==================================================================================================
// Constants
//==================================================================================================
// Define the Height of the Small Window============================================================
const WINDOW_HEIGHT: f32 = 260.0;

//==================================================================================================
// State
//==================================================================================================
#[derive(Default)]
pub struct Example {
    // Define the Last Chosen Item==================================================================
    pub choice: Option<&'static str>,
}

//==================================================================================================
// Messages
//==================================================================================================
#[derive(Debug, Clone)]
pub enum Message {
    // Define the Message for the Chosen Item=======================================================
    ItemChosen(&'static str),
}

//==================================================================================================
// Implementation
//==================================================================================================
impl Example {
    pub fn update(&mut self, message: Message) {
        let Message::ItemChosen(choice) = message;
        self.choice = Some(choice);
    }

    pub fn view(&self) -> Element<'_, Message> {
        let get_item = |label, keys, has_divider| MenuItem {
            label,
            keys: String::from(keys),
            on_press: Some(Message::ItemChosen(label)),
            has_divider,
        };

        // Dim an Item by Giving It No Message======================================================
        let export = MenuItem {
            on_press: None,
            ..get_item("Export…", "Ctrl+E", true)
        };
        let file = Menu {
            title: "File",
            items: vec![
                get_item("New", "Ctrl+N", false),
                get_item("Open…", "Ctrl+O", false),
                export,
            ],
        };
        let view = Menu {
            title: "View",
            items: vec![
                get_item("Larger", "Ctrl++", false),
                get_item("Smaller", "Ctrl+-", false),
            ],
        };
        let choice = self.choice.unwrap_or("Open a Menu");
        container(column![get_menu_bar(vec![file, view]), center(text(choice))])
            .height(WINDOW_HEIGHT)
            .padding(1)
            .style(|theme| container::Style {
                border: border::width(1).color(theme.palette().text.scale_alpha(0.2)),
                ..get_window_color(theme).into()
            })
            .into()
    }
}
