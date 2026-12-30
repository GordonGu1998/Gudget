//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::{center, column, text};
use iced::{Element, theme::Mode};

// Import the Theme the Button and the Card=========================================================
use gudget::button::get_primary_button;
use gudget::card::get_card;
use gudget::fonts;
use gudget::theme::{ThemeOption, get_window_style};

//==================================================================================================
// State
//==================================================================================================
#[derive(Default)]
struct App {
    count: u32,
}

//==================================================================================================
// Messages
//==================================================================================================
#[derive(Debug, Clone)]
enum Message {
    AddPressed,
}

//==================================================================================================
// Implementation
//==================================================================================================
impl App {
    fn update(&mut self, message: Message) {
        match message {
            Message::AddPressed => self.count += 1,
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let count = text(format!("Pressed: {}", self.count));
        let button = get_primary_button("Add", Some(Message::AddPressed));
        center(get_card(
            "Counter",
            column![count, button].spacing(10).into(),
        ))
        .into()
    }
}

//==================================================================================================
// Function Name: main
//   Description: Open a window with one card.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn main() -> iced::Result {
    let app = iced::application(App::default, App::update, App::view)
        .default_font(fonts::REGULAR)
        .theme(|_: &App| ThemeOption::Light.resolve(Mode::None))
        .style(|_: &App, theme| get_window_style(theme));
    fonts::BYTES
        .iter()
        .fold(app, |app, bytes| app.font(*bytes))
        .run()
}
