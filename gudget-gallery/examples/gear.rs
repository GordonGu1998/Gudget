//==================================================================================================
// Import
//==================================================================================================
// Import the Shared Pointer to a Mesh==============================================================
use std::sync::Arc;

// Import Components from the Iced Library==========================================================
use iced::widget::center;
use iced::{Element, Task, theme::Mode};

// Import the Theme and the Card====================================================================
use gudget::card::get_plot_card;
use gudget::fonts;
use gudget::theme::{ThemeOption, get_window_style};

// Import the 3D View===============================================================================
use gudget::model::mesh::Mesh3D;
use gudget::model::model_view::{ModelDisplay, ModelView, ViewParts};
use gudget::model::render_backend::{RenderBackend, get_render_backend};
use gudget::model::viewport::ViewportEvent;

// Import the Mesh of a Gear Which Any Mesh of Your Own Can Replace=================================
use gudget_gallery::model::{GearShape, get_gear};

//==================================================================================================
// State
//==================================================================================================
struct App {
    gear: Arc<Mesh3D>,
    view: ModelView,
    backend: RenderBackend,
}

//==================================================================================================
// Messages
//==================================================================================================
#[derive(Debug, Clone)]
enum Message {
    GraphicsReceived(iced::system::Information),
    ViewportChanged(ViewportEvent),
    FitPressed,
}

//==================================================================================================
// Implementation
//==================================================================================================
impl App {
    fn new() -> (Self, Task<Message>) {
        let mut app = Self {
            gear: Arc::new(get_gear(GearShape::default())),
            view: ModelView::default(),
            backend: RenderBackend::Cpu,
        };
        app.draw();

        // Ask Whether the Window Has a Graphics Card===============================================
        let graphics = iced::system::information().map(Message::GraphicsReceived);
        (app, graphics)
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::GraphicsReceived(information) => {
                self.backend = get_render_backend(
                    &information.graphics_backend,
                    &information.graphics_adapter,
                    None,
                );
            }
            Message::ViewportChanged(event) => self.view.update(event),
            Message::FitPressed => self.view.fit(),
        }
        self.draw();
    }

    // Draw the Gear after Every Change of the View=================================================
    fn draw(&mut self) {
        let display = ModelDisplay {
            backend: self.backend,
            background: [255, 255, 255],
            line_thickness: 1,
            resolution: 1200,
            scale_factor: 1.0,
        };
        self.view.show(0, &self.gear, display);
    }

    fn view(&self) -> Element<'_, Message> {
        let model = self.view.get_view(
            Message::ViewportChanged,
            ViewParts {
                title: String::from("Gear"),
                on_fit: Some(Message::FitPressed),
                has_help: true,
                has_axes: true,
                pick: false,
                left: None,
            },
        );
        center(get_plot_card(model)).padding(16).into()
    }
}

//==================================================================================================
// Function Name: main
//   Description: Open a window with a gear to turn.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn main() -> iced::Result {
    let app = iced::application(App::new, App::update, App::view)
        .default_font(fonts::REGULAR)
        .theme(|_: &App| ThemeOption::Light.resolve(Mode::None))
        .style(|_: &App, theme| get_window_style(theme));
    fonts::BYTES
        .iter()
        .fold(app, |app, bytes| app.font(*bytes))
        .run()
}
