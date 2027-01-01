//==================================================================================================
// Import
//==================================================================================================
// Import the Example and the Look of the Library===================================================
use gudget::plot::backend::register_plot_fonts;
use gudget::sizes::MIN_WINDOW_SIZE;
use gudget::{fonts, theme};
use gudget_gallery::{Gallery, Message};
use iced::{Size, window};

//==================================================================================================
// Processing
//==================================================================================================
//==================================================================================================
// Function Name: main
//   Description: Show every widget of the library in one window.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn main() -> iced::Result {
    // Give the Plots Their Typeface before the First One Is Drawn==================================
    register_plot_fonts();

    // Ask Which Graphics the Window Uses to Choose How the 3D Models Are Drawn=====================
    let start = || {
        let graphics = iced::system::information().map(Message::GraphicsReceived);
        (Gallery::default(), graphics)
    };
    let app = iced::application(start, Gallery::update, Gallery::view)
        .title("Gudget Gallery")
        .subscription(Gallery::subscription)
        .theme(Gallery::theme)
        .style(|_: &Gallery, theme| theme::get_window_style(theme))
        .default_font(fonts::REGULAR)
        .window(window::Settings {
            size: Size::new(1512.0, 821.0),
            min_size: Some(MIN_WINDOW_SIZE),
            ..window::Settings::default()
        });
    fonts::BYTES
        .iter()
        .fold(app, |app, bytes| app.font(*bytes))
        .run()
}
