//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::mouse::{self, Button, Cursor, ScrollDelta};
use iced::widget::canvas::{self, Action, Frame, Geometry, Path, Stroke, Text};
use iced::{Color, Event, Pixels, Point, Rectangle, Renderer, Theme, alignment, keyboard};

// Import the Fonts from the Gudget Library=========================================================
use gudget::fonts;

// Import the Camera and the Operations on Vectors==================================================
use crate::camera::{Camera, get_axes};
use crate::vector::dot;

//==================================================================================================
// Constants
//==================================================================================================
// Define the Triad Axis Length the Corner Distance and the Tip Radius==============================
const TRIAD_LENGTH: f32 = 38.0;
const TRIAD_MARGIN: f32 = 14.0;
const TRIAD_DISC_RADIUS: f32 = 10.0;
const TRIAD_TEXT_SIZE: f32 = 13.0;
const TRIAD_LINE_WIDTH: f32 = 2.0;

// Define the Reach and the Radius of the Small Circle at the Negative End of an Axis===============
const TRIAD_NEGATIVE_LENGTH: f32 = 24.0;
const TRIAD_NEGATIVE_RADIUS: f32 = 4.5;

// Define the Wheel Steps a Scroll in Pixels Counts For as a Trackpad Gives Many Small Ones=========
const PIXELS_PER_STEP: f32 = 40.0;

// Define How Far the Mouse Must Move with a Button Held for a Press to Be a Drag and Not a Click===
const CLICK_PIXELS: f32 = 4.0;

//==================================================================================================
// State
//==================================================================================================
// Declare What the User Did to the View with the Mouse=============================================
/// What the user did with the mouse over a view.
///
/// The positions `x` and `y` run from -1 to 1 across the view and up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ViewportEvent {
    // Define a Drag in Pixels over a Viewport of a Given Height Which Pans or Orbits===============
    /// The mouse moved with a button held.
    Dragged {
        // Define the Pixels to the Right after the Last Event--------------------------------------
        /// Pixels to the right since the last event.
        dx: f64,
        // Define the Pixels Down after the Last Event----------------------------------------------
        /// Pixels down since the last event.
        dy: f64,
        // Define Whether the Drag Moves the Model Instead of Turning It----------------------------
        /// Whether the drag moves the model instead of turning it.
        pan: bool,
        // Define the Height of the View in Pixels--------------------------------------------------
        /// Height of the view in pixels.
        height: f64,
    },

    // Define the End of a Drag---------------------------------------------------------------------
    /// The button was released after a drag.
    DragEnded,

    // Define the Click Position in Normalized Viewport Coordinates=================================
    /// The mouse moved without a button held. It is sent only when picking is on.
    Hovered {
        // Define the Position across the View------------------------------------------------------
        /// Position across the view.
        x: f64,
        // Define the Position Up the View----------------------------------------------------------
        /// Position up the view.
        y: f64,
        // Define the Width of the View Divided by Its Height---------------------------------------
        /// Width of the view divided by its height.
        aspect: f64,
        // Define the Height of the View in Pixels--------------------------------------------------
        /// Height of the view in pixels.
        height: f64,
    },

    // Tell That the Left Button Was Clicked without a Drag=========================================
    /// The left button was clicked without a drag. It is sent only when picking is on.
    Clicked {
        // Define the Position across the View------------------------------------------------------
        /// Position across the view.
        x: f64,
        // Define the Position Up the View----------------------------------------------------------
        /// Position up the view.
        y: f64,
        // Define the Width of the View Divided by Its Height---------------------------------------
        /// Width of the view divided by its height.
        aspect: f64,
        // Define the Height of the View in Pixels--------------------------------------------------
        /// Height of the view in pixels.
        height: f64,
    },

    // Define the Wheel Step Count Positive for Zooming In==========================================
    /// The wheel was turned over the view.
    Zoomed {
        // Define the Steps of the Wheel------------------------------------------------------------
        /// Steps of the wheel, positive to zoom in.
        steps: f64,
        // Define the Position across the View------------------------------------------------------
        /// Position across the view.
        x: f64,
        // Define the Position Up the View----------------------------------------------------------
        /// Position up the view.
        y: f64,
        // Define the Width of the View Divided by Its Height---------------------------------------
        /// Width of the view divided by its height.
        aspect: f64,
    },
}

// Declare the Layer over the Model That Takes the Mouse and Draws the Triad of the Axes============
/// The layer over a model that takes the mouse and draws the axes.
///
/// [`ModelView`](crate::model_view::ModelView) already contains it.
pub struct Viewport3D<'a, Message> {
    // Define the Camera Whose Axes the Triad Shows=================================================
    /// The camera whose directions the axes show.
    pub camera: &'a Camera,

    // Define the Message That Carries an Event of the Mouse========================================
    /// Makes the message for an event of the mouse.
    pub on_event: fn(ViewportEvent) -> Message,

    // Define Whether the Layer Reports Hover and Click Positions===================================
    /// Whether the layer reports where the mouse points and clicks.
    pub pick: bool,

    // Define Whether the Triad of the Axes Is Drawn================================================
    /// Whether the X, Y and Z axes are drawn.
    pub has_axes: bool,
}

// Declare the Mouse State Remembered between Events================================================
/// What the layer remembers between two events of the mouse.
#[derive(Debug, Default)]
pub struct ViewportState {
    // Define the Mouse Button Held Down============================================================
    held: Option<Button>,

    // Define the Last Place of the Mouse===========================================================
    last: Option<Point>,

    // Define the Place Where the Button Went Down==================================================
    pressed_at: Option<Point>,

    // Define Whether the Mouse Moved with the Button Down==========================================
    moved: bool,

    // Define Whether the Shift Key Is Held Down====================================================
    shift: bool,
}

//==================================================================================================
// Widget Logic
//==================================================================================================
impl<Message: Clone> canvas::Program<Message> for Viewport3D<'_, Message> {
    type State = ViewportState;

    //==============================================================================================
    // Function Name: update
    //   Description: Define how the mouse and the wheel move the view.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn update(
        &self,
        state: &mut ViewportState,
        event: &Event,
        bounds: Rectangle,
        cursor: Cursor,
    ) -> Option<Action<Message>> {
        // Give a Collapsed View a Side of One Pixel So Its Shares Stay Numbers=====================
        let (width, height) = (bounds.width.max(1.0), bounds.height.max(1.0));
        match event {
            // Remember Whether Shift Is Down Which Turns a Drag with the Left Button into a Pan====
            Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
                state.shift = modifiers.shift();
                None
            }

            // Start a Drag with Any of the Three Buttons When the Mouse Is in the Viewport=========
            Event::Mouse(mouse::Event::ButtonPressed(button))
                if matches!(button, Button::Left | Button::Right | Button::Middle) =>
            {
                let position = cursor.position_in(bounds)?;
                state.held = Some(*button);
                state.last = Some(position);
                state.pressed_at = Some(position);
                state.moved = false;
                Some(Action::capture())
            }

            // Turn the Movement of the Mouse into a Drag While a Button Is Held====================
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                let Some(button) = state.held else {
                    // Report Where the Mouse Rests When Asked To Leaving the Event to Others=======
                    let position = cursor.position_from(bounds.position())?;
                    return self.pick.then(|| {
                        Action::publish((self.on_event)(ViewportEvent::Hovered {
                            x: f64::from(2.0 * position.x / width - 1.0),
                            y: f64::from(1.0 - 2.0 * position.y / height),
                            aspect: f64::from(width / height),
                            height: f64::from(height),
                        }))
                    });
                };
                let last = state.last?;
                let position = cursor.position_from(bounds.position())?;

                // Keep a Press That Has Not Moved Far as a Click When Picking======================
                if let Some(start) = state.pressed_at
                    && self.pick
                    && !state.moved
                {
                    if (position.x - start.x).hypot(position.y - start.y) < CLICK_PIXELS {
                        return Some(Action::capture());
                    }
                    state.moved = true;
                }
                state.last = Some(position);
                let pan = button != Button::Left || state.shift;
                let event = ViewportEvent::Dragged {
                    dx: f64::from(position.x - last.x),
                    dy: f64::from(position.y - last.y),
                    pan,
                    height: f64::from(height),
                };
                Some(Action::publish((self.on_event)(event)).and_capture())
            }

            // End the Drag When the Button Is Released=============================================
            Event::Mouse(mouse::Event::ButtonReleased(button)) if state.held == Some(*button) => {
                let is_click = self.pick && !state.moved && *button == Button::Left;
                let position = state.pressed_at;
                state.held = None;
                state.last = None;
                state.pressed_at = None;

                // Report a Click Where the Button Went Down Ending No Drag That Never Began========
                if let (true, Some(position)) = (is_click, position) {
                    return Some(
                        Action::publish((self.on_event)(ViewportEvent::Clicked {
                            x: f64::from(2.0 * position.x / width - 1.0),
                            y: f64::from(1.0 - 2.0 * position.y / height),
                            aspect: f64::from(width / height),
                            height: f64::from(height),
                        }))
                        .and_capture(),
                    );
                }
                Some(Action::publish((self.on_event)(ViewportEvent::DragEnded)).and_capture())
            }

            // Zoom with the Wheel or the Two Finger Scroll toward the Point under the Cursor=======
            Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                let position = cursor.position_in(bounds)?;
                let steps = match *delta {
                    ScrollDelta::Lines { y, .. } => y,
                    ScrollDelta::Pixels { y, .. } => y / PIXELS_PER_STEP,
                };
                let event = ViewportEvent::Zoomed {
                    steps: f64::from(steps),
                    x: f64::from(2.0 * position.x / width - 1.0),
                    y: f64::from(1.0 - 2.0 * position.y / height),
                    aspect: f64::from(width / height),
                };
                Some(Action::publish((self.on_event)(event)).and_capture())
            }
            _ => None,
        }
    }

    //==============================================================================================
    // Function Name: draw
    //   Description: Define the triad of the axes in the lower left corner.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn draw(
        &self,
        _state: &ViewportState,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: Cursor,
    ) -> Vec<Geometry> {
        if !self.has_axes {
            return Vec::new();
        }
        let mut frame = Frame::new(renderer, bounds.size());
        let inset = TRIAD_MARGIN + TRIAD_LENGTH + TRIAD_DISC_RADIUS;
        let origin = Point::new(inset, bounds.height - inset);
        let (right, up, forward) = get_axes(self.camera);

        // Collect the Two Ends of the Three Axes as Directions with Their Depth====================
        let axes = [
            ("X", [1.0, 0.0, 0.0], Color::from_rgb8(255, 51, 82)),
            ("Y", [0.0, 1.0, 0.0], Color::from_rgb8(139, 220, 0)),
            ("Z", [0.0, 0.0, 1.0], Color::from_rgb8(40, 144, 255)),
        ];
        let mut ends: Vec<(&str, [f64; 3], Color, bool)> = Vec::with_capacity(6);
        for (label, axis, color) in axes {
            ends.push((label, axis, color, true));
            ends.push((label, axis.map(|value| -value), color, false));
        }
        ends.sort_by(|a, b| dot(b.1, forward).total_cmp(&dot(a.1, forward)));

        // Draw the Ends from the Farthest to the Nearest===========================================
        for (label, direction, color, is_positive) in ends {
            let depth = dot(direction, forward);
            let fade = if depth > 0.25 { 0.55 } else { 1.0 };
            let reach = if is_positive {
                TRIAD_LENGTH
            } else {
                TRIAD_NEGATIVE_LENGTH
            };
            let tip = Point::new(
                origin.x + reach * dot(direction, right) as f32,
                origin.y - reach * dot(direction, up) as f32,
            );
            if is_positive {
                frame.stroke(
                    &Path::line(origin, tip),
                    Stroke::default()
                        .with_color(color.scale_alpha(fade))
                        .with_width(TRIAD_LINE_WIDTH),
                );
                frame.fill(
                    &Path::circle(tip, TRIAD_DISC_RADIUS),
                    color.scale_alpha(fade),
                );
                frame.fill_text(Text {
                    content: label.to_string(),
                    position: tip,
                    color: Color::from_rgb8(24, 24, 24).scale_alpha(fade.max(0.8)),
                    size: Pixels(TRIAD_TEXT_SIZE),
                    font: fonts::BOLD,
                    align_x: iced::advanced::text::Alignment::Center,
                    align_y: alignment::Vertical::Center,
                    ..Text::default()
                });
            } else {
                let circle = Path::circle(tip, TRIAD_NEGATIVE_RADIUS);
                frame.fill(&circle, color.scale_alpha(0.25 * fade));
                frame.stroke(
                    &circle,
                    Stroke::default()
                        .with_color(color.scale_alpha(0.8 * fade))
                        .with_width(1.5),
                );
            }
        }
        vec![frame.into_geometry()]
    }

    //==============================================================================================
    // Function Name: mouse_interaction
    //   Description: Define the cursor over the viewport and the hand while a drag goes on.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn mouse_interaction(
        &self,
        state: &ViewportState,
        bounds: Rectangle,
        cursor: Cursor,
    ) -> mouse::Interaction {
        if state.held.is_some() {
            mouse::Interaction::Grabbing
        } else if cursor.is_over(bounds) {
            mouse::Interaction::Grab
        } else {
            mouse::Interaction::None
        }
    }
}
