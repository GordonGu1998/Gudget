//! Unified desktop UI toolkit for Rust built on Iced, with cohesive light and dark themes.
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
/// The typeface and the icon font.
pub mod fonts;
/// Sizes shared by the pages of every program.
pub mod sizes;
/// Styles for the widgets of Iced, to give your own widgets the same look.
pub mod style;
/// The light and the dark theme with their colors.
pub mod theme;

// Declare the Bars and the Pages of the Window=====================================================
/// The bars that lead through a program.
pub mod bar;
/// The menu bar for a system without a native one.
pub mod menu;
/// The layout of a window and of its pages.
pub mod page;
mod page_row;

// Declare the Widgets==============================================================================
/// Buttons for the main action, other actions and the corners of a card.
pub mod button;
/// Cards with a title, and what goes around them.
pub mod card;
/// Radio buttons and switches.
pub mod choice;
/// The color picker.
pub mod color;
/// The date picker and its calendar date.
pub mod date;
/// Messages, and the progress of a long operation.
pub mod dialog;
mod drag_area;
mod dropdown;
mod equal_row;
mod event;
mod focus;
/// Forms whose labels, boxes and units line up.
pub mod form;
/// Tooltips, information icons and messages under a form.
pub mod help;
mod key_layer;
/// Controls placed over a plot.
pub mod overlay;
/// Small controls and labels that float over a plot.
pub mod pill;
mod popover;
/// The progress bar.
pub mod progress;
mod sign;
/// The table with numbered rows.
pub mod table;
/// Large tiles with a picture to choose from.
pub mod tile;
mod whole;

// Declare the Reading and Writing of Numbers in Text Boxes=========================================
/// Checks for the numbers typed into a form.
pub mod entry;

// Declare the Optional Plots and 3D Views==========================================================
/// Interactive GPU and CPU 3D mesh viewer with picking and highlighting (feature `model`).
#[cfg(feature = "model")]
pub mod model;
/// Interactive 2D heatmaps, 1D line and scatter plots, and colorbars (feature `plot`).
#[cfg(feature = "plot")]
pub mod plot;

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
