//==================================================================================================
// Import
//==================================================================================================
// Import the Example and the Look of the Library===================================================
use gudget::{fonts, theme};
use gudget_gallery::Gallery;
use gudget_plot::backend::register_plot_fonts;

//==================================================================================================
// Processing
//==================================================================================================
//==================================================================================================
// Function Name: main
//   Description: Show every widget of the library in one window.
//     Edit Date: Dec 29th, 2026.
//==================================================================================================
fn main() -> iced::Result {
    // Give the Plots Their Typeface before the First One Is Drawn==================================
    register_plot_fonts();
    let app = iced::application(Gallery::default, Gallery::update, Gallery::view)
        .title("Gudget Gallery")
        .subscription(Gallery::subscription)
        .theme(Gallery::theme)
        .style(|_: &Gallery, theme| theme::get_window_style(theme))
        .default_font(fonts::REGULAR)
        .window_size((1512.0, 821.0));
    fonts::BYTES
        .iter()
        .fold(app, |app, bytes| app.font(*bytes))
        .run()
}
