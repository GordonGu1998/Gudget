//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Quad, Renderer as _};
use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::{
    Background, Border, Color, Element, Event, Length, Point, Rectangle, Renderer, Size, Theme,
    border, mouse, touch,
};

// Import the Check of a Press======================================================================
use crate::event::is_press;

// Import the Radius and the Shadow of the Controls=================================================
use crate::style::{CONTROL_RADIUS, SEGMENT_SHADOW};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Size of the Knob and the Width of Its White Border====================================
const KNOB_SIZE: f32 = 18.0;
const KNOB_BORDER_WIDTH: f32 = 3.0;

//==================================================================================================
// State
//==================================================================================================
// Declare a Colored Area with a Knob Dragged across It=============================================
pub struct DragArea<'a, Message> {
    // Define the Size and the Colors Laid over Each Other==========================================
    size: Size,

    // Define the Fills Drawn over Each Other=======================================================
    layers: Vec<Background>,

    // Define the Place of the Knob as Shares of the Size and Its Color=============================
    knob: Point,

    // Define the Color of the Handle===============================================================
    color: Color,

    // Define the Message for a New Place of the Knob===============================================
    on_moved: Box<dyn Fn(f32, f32) -> Message + 'a>,
}

// Declare Whether the Knob Is Held=================================================================
#[derive(Default)]
struct DragState {
    // Define Whether the Mouse Holds the Handle====================================================
    is_held: bool,
}

//==================================================================================================
// Implementation
//==================================================================================================
impl<'a, Message> DragArea<'a, Message> {
    //==============================================================================================
    // New Structure
    //==============================================================================================
    pub fn new(
        size: Size,
        layers: Vec<Background>,
        knob: Point,
        color: Color,
        on_moved: impl Fn(f32, f32) -> Message + 'a,
    ) -> Self {
        Self {
            size,
            layers,
            knob,
            color,
            on_moved: Box::new(on_moved),
        }
    }
}

//==================================================================================================
// Widget Logic
//==================================================================================================
impl<Message> Widget<Message, Theme, Renderer> for DragArea<'_, Message> {
    //==============================================================================================
    // Function Name: tag
    //   Description: Mark the state as the one of a knob.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<DragState>()
    }

    //==============================================================================================
    // Function Name: state
    //   Description: Start with a knob nobody holds.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn state(&self) -> tree::State {
        tree::State::new(DragState::default())
    }

    //==============================================================================================
    // Function Name: size
    //   Description: Take the fixed size of the area.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn size(&self) -> Size<Length> {
        Size::new(
            Length::Fixed(self.size.width),
            Length::Fixed(self.size.height),
        )
    }

    //==============================================================================================
    // Function Name: layout
    //   Description: Lay the area out in its fixed size.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::atomic(limits, self.size.width, self.size.height)
    }

    //==============================================================================================
    // Function Name: update
    //   Description: Follow the cursor from a press until the release also outside the area.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<DragState>();
        let bounds = layout.bounds();
        let is_moved = match event {
            _ if is_press(event) => {
                state.is_held = cursor.is_over(bounds);
                state.is_held
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. }) => {
                state.is_held = false;
                false
            }
            Event::Mouse(mouse::Event::CursorMoved { .. })
            | Event::Touch(touch::Event::FingerMoved { .. }) => state.is_held,
            _ => false,
        };
        if is_moved && let Some(place) = cursor.land().position() {
            let get_share = |place: f32, start: f32, length: f32| {
                ((place - start) / length.max(1.0)).clamp(0.0, 1.0)
            };
            shell.publish((self.on_moved)(
                get_share(place.x, bounds.x, bounds.width),
                get_share(place.y, bounds.y, bounds.height),
            ));
            shell.capture_event();
        }
    }

    //==============================================================================================
    // Function Name: mouse_interaction
    //   Description: Show a hand over the area and a closed one while the knob is held.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        if tree.state.downcast_ref::<DragState>().is_held {
            mouse::Interaction::Grabbing
        } else if cursor.is_over(layout.bounds()) {
            mouse::Interaction::Grab
        } else {
            mouse::Interaction::None
        }
    }

    //==============================================================================================
    // Function Name: draw
    //   Description: Draw the colors and the knob which stays inside the area.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        for layer in &self.layers {
            let area = Quad {
                bounds,
                border: border::rounded(CONTROL_RADIUS.min(bounds.height / 2.0)),
                ..Quad::default()
            };
            renderer.fill_quad(area, *layer);
        }
        let size = KNOB_SIZE.min(bounds.height).min(bounds.width);
        let knob = Quad {
            bounds: Rectangle {
                x: bounds.x + self.knob.x * (bounds.width - size),
                y: bounds.y + self.knob.y * (bounds.height - size),
                width: size,
                height: size,
            },
            border: Border {
                color: Color::WHITE,
                width: KNOB_BORDER_WIDTH,
                radius: (size / 2.0).into(),
            },
            shadow: SEGMENT_SHADOW,
            ..Quad::default()
        };
        renderer.fill_quad(knob, self.color);
    }
}

// Convert the Area into an Element=================================================================
impl<'a, Message: 'a> From<DragArea<'a, Message>> for Element<'a, Message> {
    //==============================================================================================
    // Function Name: from
    //   Description: Convert the area into a widget element.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn from(area: DragArea<'a, Message>) -> Self {
        Element::new(area)
    }
}
