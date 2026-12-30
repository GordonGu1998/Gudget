//! Theme, page layout and widgets shared by engineering programs built on Iced.
//!
//! A widget takes only texts, numbers, choices and colors, and returns the message of the caller.
//! No module here knows what a program computes.
//!
//! A program sets the theme and the fonts once:
//!
//! ```no_run
//! # #[derive(Default)] struct App;
//! # impl App {
//! #     fn update(&mut self, _: ()) {}
//! #     fn view(&self) -> iced::Element<'_, ()> { iced::widget::text("").into() }
//! # }
//! use gudget::{fonts, theme};
//!
//! fn main() -> iced::Result {
//!     fonts::BYTES
//!         .iter()
//!         .fold(
//!             iced::application(App::default, App::update, App::view),
//!             |app, bytes| app.font(*bytes),
//!         )
//!         .default_font(fonts::REGULAR)
//!         .theme(|_: &App| theme::ThemeOption::Light.resolve(iced::theme::Mode::None))
//!         .style(|_: &App, theme| theme::get_window_style(theme))
//!         .run()
//! }
//! ```

//==================================================================================================
// Declaration
//==================================================================================================
// Declare the Look Shared by Every Program=========================================================
pub mod fonts;
pub mod sizes;
pub mod style;
pub mod theme;

// Declare the Bars and the Pages of the Window=====================================================
pub mod bar;
pub mod menu;
pub mod page;
mod page_row;

// Declare the Widgets==============================================================================
pub mod button;
pub mod card;
pub mod choice;
pub mod color;
pub mod date;
pub mod dialog;
mod drag_area;
mod equal_row;
pub mod form;
pub mod help;
mod key_layer;
pub mod overlay;
pub mod pill;
mod popover;
pub mod progress;
pub mod table;
pub mod tile;

// Declare the Reading and Writing of Numbers in Text Boxes=========================================
pub mod entry;

//==================================================================================================
// Import
//==================================================================================================
// Hand the Icons on So a Program Needs No Icon Library of Its Own==================================
pub use lucide_icons::Icon;

//==================================================================================================
// Check
//==================================================================================================
// Compile the Program in the Introduction with the Tests===========================================
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Introduction;
