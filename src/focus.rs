//==================================================================================================
// Import
//==================================================================================================
// Import the Type That Any Widget Can Hand to an Operation=========================================
use std::any::Any;

// Import Components from the Iced Library==========================================================
use iced::advanced::widget::operation::{Focusable, Outcome, Scrollable, TextInput, scrollable};
use iced::advanced::widget::{Id, Operation, Tree};
use iced::advanced::{Layout, Shell, clipboard};
use iced::keyboard::key::Named;
use iced::{Element, Event, Point, Rectangle, Renderer, Vector, mouse};

// Import the Keys and Presses======================================================================
use crate::event::{get_enter, get_text_event, is_key, is_press, is_tab, is_typing};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Sign without a Width Which Sets a Hint Apart from an Equal Text=======================
pub const HINT_MARK: char = '\u{200b}';

// Define the Space Kept between a Text Box and the Edge of a Scrolled Page=========================
const EDGE_GAP: f32 = 16.0;

//==================================================================================================
// State
//==================================================================================================
// Declare a Scrolled Part of the Window with What It Shows=========================================
struct ScrollArea {
    bounds: Rectangle,
    content_bounds: Rectangle,
    translation: Vector,
}

// Declare a Text Box with the Scrolled Parts around It from Outside to Inside======================
struct TextBox {
    bounds: Rectangle,
    areas: Vec<usize>,
}

// Declare the Text Boxes and the Scrolled Parts Found in the Order of the Window===================
#[derive(Default)]
struct Survey {
    areas: Vec<ScrollArea>,
    boxes: Vec<TextBox>,

    // Define the Box with the Cursor===============================================================
    focused: Option<usize>,

    // Define the Scrolled Parts around the Widget Visited Now and the One About to Be Entered======
    open: Vec<usize>,
    entered: Option<usize>,
}

// Declare What Changes in the Window by the Number of the Box and of the Scrolled Part=============
#[derive(Default)]
struct Change {
    steps: Vec<(usize, Vector)>,
    focus: Option<usize>,
    select: Option<usize>,

    // Define the Number of Boxes and of Scrolled Parts Visited So Far==============================
    num_box: usize,
    num_area: usize,
}

// Declare the Content of a Layer with What Is Needed to Reach Its Boxes============================
pub struct Part<'p, 'a, Message> {
    pub content: &'p mut Element<'a, Message>,
    pub tree: &'p mut Tree,
    pub layout: Layout<'p>,
    pub renderer: &'p Renderer,
}

// Declare a Reader of the Box with the Cursor======================================================
#[derive(Default)]
struct Reader {
    num_box: usize,
    text: Option<String>,

    // Define the Number and the Text of the Box with the Cursor====================================
    focused: Option<(usize, String)>,
}

// Declare What the User Changes in a Text Box and Has Not Confirmed================================
#[derive(Default)]
pub struct Edit {
    // Define the Number of the Box and Its Text before the First Key===============================
    before: Option<(usize, String)>,
}

// Declare What a Layer Hands to a Program Which Confirms a Text by Itself==========================
struct Request<Message> {
    is_wanted: Option<bool>,
    messages: Option<Vec<Message>>,
}

// Declare the Question of the Program with the Messages It Has Got=================================
pub struct Confirm<Message> {
    pub messages: Option<Vec<Message>>,
}

//==================================================================================================
// Implementation
//==================================================================================================
impl Survey {
    //==============================================================================================
    // Function Name: get_steps
    //   Description: Get the scrolling that shows a box and the place of its middle on the screen.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn get_steps(&self, index: usize) -> (Vec<(usize, Vector)>, Point) {
        let TextBox { bounds, areas } = &self.boxes[index];
        let mut bounds = *bounds;
        let mut steps = Vec::with_capacity(areas.len());
        for &number in areas.iter().rev() {
            let area = &self.areas[number];
            let get_step =
                |start: f32, length: f32, low: f32, space: f32, content: f32, now: f32| {
                    let before = start - now - (low + EDGE_GAP);
                    let behind = start - now + length - (low + space - EDGE_GAP);
                    let step = if before < 0.0 {
                        before
                    } else {
                        behind.max(0.0).min(before)
                    };
                    (now + step).clamp(0.0, (content - space).max(0.0)) - now
                };
            let (view, content, now) = (area.bounds, area.content_bounds, area.translation);
            let step = Vector::new(
                get_step(
                    bounds.x,
                    bounds.width,
                    view.x,
                    view.width,
                    content.width,
                    now.x,
                ),
                get_step(
                    bounds.y,
                    bounds.height,
                    view.y,
                    view.height,
                    content.height,
                    now.y,
                ),
            );
            steps.push((number, step));
            bounds = bounds - now - step;
        }
        (steps, bounds.center())
    }
}

impl Operation for Survey {
    //==============================================================================================
    // Function Name: traverse
    //   Description: Visit the content of a widget and note the scrolled part it belongs to.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        let entered = self.entered.take();
        self.open.extend(entered);
        operate(self);
        if entered.is_some() {
            self.open.pop();
        }
    }

    //==============================================================================================
    // Function Name: scrollable
    //   Description: Note a scrolled part whose content comes next.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        content_bounds: Rectangle,
        translation: Vector,
        _state: &mut dyn Scrollable,
    ) {
        self.entered = Some(self.areas.len());
        self.areas.push(ScrollArea {
            bounds,
            content_bounds,
            translation,
        });
    }

    //==============================================================================================
    // Function Name: focusable
    //   Description: Note a text box and whether it has the cursor.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn focusable(&mut self, _id: Option<&Id>, bounds: Rectangle, state: &mut dyn Focusable) {
        if state.is_focused() {
            self.focused = Some(self.boxes.len());
        }
        self.boxes.push(TextBox {
            bounds,
            areas: self.open.clone(),
        });
    }
}

impl Operation for Change {
    //==============================================================================================
    // Function Name: traverse
    //   Description: Visit the content of every widget.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    //==============================================================================================
    // Function Name: scrollable
    //   Description: Scroll a part of the window by its step.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        content_bounds: Rectangle,
        _translation: Vector,
        state: &mut dyn Scrollable,
    ) {
        for (number, step) in &self.steps {
            if *number == self.num_area && *step != Vector::ZERO {
                let offset = scrollable::AbsoluteOffset {
                    x: step.x,
                    y: step.y,
                };
                state.scroll_by(offset, bounds, content_bounds);
            }
        }
        self.num_area += 1;
    }

    //==============================================================================================
    // Function Name: text_input
    //   Description: Select the text of the box so typing replaces it.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn text_input(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn TextInput) {
        if self.select == Some(self.num_box) {
            state.select_all();
        }
    }

    //==============================================================================================
    // Function Name: focusable
    //   Description: Give the cursor to one box and take it from all others.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        if let Some(focus) = self.focus {
            if focus == self.num_box {
                state.focus();
            } else {
                state.unfocus();
            }
        }
        self.num_box += 1;
    }
}

impl Operation for Reader {
    //==============================================================================================
    // Function Name: traverse
    //   Description: Visit the content of every widget.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    //==============================================================================================
    // Function Name: text_input
    //   Description: Note the text of a box with one line.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn text_input(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn TextInput) {
        self.text = Some(state.text().to_owned());
    }

    //==============================================================================================
    // Function Name: focusable
    //   Description: Keep the text of the box with the cursor.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        let text = self.text.take();
        if state.is_focused() {
            self.focused = text.map(|text| (self.num_box, text));
        }
        self.num_box += 1;
    }
}

impl<Message> Part<'_, '_, Message> {
    //==============================================================================================
    // Function Name: operate
    //   Description: Run an operation on the content.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn operate(&mut self, operation: &mut dyn Operation) {
        self.content
            .as_widget_mut()
            .operate(self.tree, self.layout, self.renderer, operation);
    }

    //==============================================================================================
    // Function Name: get_focused
    //   Description: Get the number and the text of the box with the cursor.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn get_focused(&mut self) -> Option<(usize, String)> {
        let mut reader = Reader::default();
        self.operate(&mut reader);
        reader.focused
    }

    //==============================================================================================
    // Function Name: get_pointer
    //   Description: Get the shape of the pointer at a place.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn get_pointer(&self, place: Point) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            self.tree,
            self.layout,
            mouse::Cursor::Available(place),
            &self.layout.bounds(),
            self.renderer,
        )
    }

    //==============================================================================================
    // Function Name: move_focus
    //   Description: Move the cursor to the next or the previous text box and tell if there is one.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn move_focus(&mut self, is_back: bool) -> bool {
        // Find the Text Boxes and the One with the Cursor==========================================
        let mut survey = Survey::default();
        self.operate(&mut survey);
        let count = survey.boxes.len();

        // Try the Boxes in Turn and Start Again at the Other End===================================
        for distance in 1..=count {
            let index = match (survey.focused, is_back) {
                (Some(focused), false) => (focused + distance) % count,
                (Some(focused), true) => (focused + count - distance) % count,
                (None, false) => distance - 1,
                (None, true) => count - distance,
            };

            // Scroll to the Box and Pass over One That Takes No Text as the Pointer Shows There====
            let (mut steps, middle) = survey.get_steps(index);
            let mut change = Change {
                steps: steps.clone(),
                ..Change::default()
            };
            self.operate(&mut change);
            let pointer = self.get_pointer(middle);
            if pointer != mouse::Interaction::Text {
                for (_, step) in &mut steps {
                    *step = Vector::ZERO - *step;
                }
                let mut change = Change {
                    steps,
                    ..Change::default()
                };
                self.operate(&mut change);
                continue;
            }

            // Select the Text after the Box Has the Cursor Which Moves It to the End===============
            for mut change in [
                Change {
                    focus: Some(index),
                    ..Change::default()
                },
                Change {
                    select: Some(index),
                    ..Change::default()
                },
            ] {
                self.operate(&mut change);
            }
            return true;
        }
        false
    }

    //==============================================================================================
    // Function Name: send
    //   Description: Hand an event to the content alone and get its messages.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn send(&mut self, event: &Event) -> Vec<Message> {
        let mut messages = Vec::new();
        self.content.as_widget_mut().update(
            self.tree,
            event,
            self.layout,
            mouse::Cursor::Unavailable,
            self.renderer,
            &mut clipboard::Null,
            &mut Shell::new(&mut messages),
            &self.layout.bounds(),
        );
        messages
    }

    //==============================================================================================
    // Function Name: restore
    //   Description: Write the earlier text into the box with the cursor and get its messages.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn restore(&mut self, number: usize, before: &str) -> Vec<Message> {
        self.operate(&mut Change {
            select: Some(number),
            ..Change::default()
        });

        // Stop Once the Box Is Empty If It Was Empty before========================================
        let messages = self.send(&get_text_event(String::new()));
        if self.get_focused().is_some_and(|(_, text)| text == before) {
            return messages;
        }
        self.send(&get_text_event(before.to_owned()))
    }

    //==============================================================================================
    // Function Name: is_over
    //   Description: Check whether the mouse is over the visible part of a box.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn is_over(&mut self, number: usize, cursor: mouse::Cursor) -> bool {
        let mut survey = Survey::default();
        self.operate(&mut survey);
        let Some(TextBox { bounds, areas }) = survey.boxes.get(number) else {
            return false;
        };
        let mut shown = Some(*bounds);
        for &area in areas.iter().rev() {
            let area = &survey.areas[area];
            shown = shown.and_then(|shown| (shown - area.translation).intersection(&area.bounds));
        }
        shown.is_some_and(|shown| cursor.is_over(shown))
    }
}

impl Edit {
    //==============================================================================================
    // Function Name: prepare
    //   Description: Confirm or bring back a changed text before an event takes the cursor away.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    pub fn prepare<Message>(
        &mut self,
        event: &Event,
        cursor: mouse::Cursor,
        part: &mut Part<'_, '_, Message>,
        shell: &mut Shell<'_, Message>,
    ) {
        // Confirm the Text of a Box Left by a Press Elsewhere======================================
        if is_press(event) {
            if let Some((number, _)) = self.before
                && !part.is_over(number, cursor)
            {
                if self.is_changed(part) {
                    publish(part.send(&get_enter()), shell);
                }
                self.before = None;
            }

        // Bring Back the Text Confirmed Last with the Escape Key===================================
        } else if is_key(event, Named::Escape) {
            if self.is_changed(part)
                && let Some((number, before)) = &self.before
            {
                publish(part.restore(*number, before), shell);
            }
            self.before = None;

        // Note the Text of a Box before the First Key==============================================
        } else if is_typing(event) && is_tab(event).is_none() {
            let focused = part.get_focused();
            if get_number(&focused) != get_number(&self.before) {
                self.before = focused;
            }
        }
    }

    //==============================================================================================
    // Function Name: finish
    //   Description: Confirm a changed text with the Tab key and move to another box.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    pub fn finish<Message>(
        &mut self,
        event: &Event,
        part: &mut Part<'_, '_, Message>,
        shell: &mut Shell<'_, Message>,
    ) {
        // Forget the Earlier Text Once the Enter Key Has Confirmed the New One=====================
        if is_key(event, Named::Enter) {
            self.before = None;
        }

        // Leave the Tab Key to a Widget Which Has Used It==========================================
        let Some(is_back) = is_tab(event) else {
            return;
        };
        let is_changed = self.is_changed(part);
        self.before = None;
        if shell.is_event_captured() {
            return;
        }

        // Confirm the Text and Move to Another Box=================================================
        if is_changed {
            publish(part.send(&get_enter()), shell);
        }
        if part.move_focus(is_back) {
            shell.capture_event();
            shell.request_redraw();
        }
    }

    //==============================================================================================
    // Function Name: answer
    //   Description: Confirm a changed text when the program asks for it.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    pub fn answer<Message: 'static>(
        &mut self,
        part: &mut Part<'_, '_, Message>,
        operation: &mut dyn Operation,
    ) {
        if self.before.is_none() {
            return;
        }
        let bounds = part.layout.bounds();
        let mut request = Request::<Message> {
            is_wanted: None,
            messages: None,
        };
        operation.custom(None, bounds, &mut request);
        match request.is_wanted {
            Some(true) if self.is_changed(part) => {
                request.messages = Some(part.send(&get_enter()));
                operation.custom(None, bounds, &mut request);
                self.before = None;
            }

            // Forget the Text Which a Layer inside This One Has Confirmed==========================
            Some(false) => self.before = None,
            _ => {}
        }
    }

    //==============================================================================================
    // Function Name: is_changed
    //   Description: Tell whether the box with the cursor shows another text than before.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn is_changed<Message>(&self, part: &mut Part<'_, '_, Message>) -> bool {
        self.before
            .as_ref()
            .zip(part.get_focused().as_ref())
            .is_some_and(|(before, focused)| before.0 == focused.0 && before.1 != focused.1)
    }
}

impl<Message: Clone + Send + 'static> Operation<Vec<Message>> for Confirm<Message> {
    //==============================================================================================
    // Function Name: traverse
    //   Description: Visit the content of every widget.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<Vec<Message>>)) {
        operate(self);
    }

    //==============================================================================================
    // Function Name: custom
    //   Description: Ask a layer for its messages and take them from the first one that has some.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Any) {
        if let Some(request) = state.downcast_mut::<Request<Message>>() {
            request.is_wanted = Some(self.messages.is_none());
            self.messages = self.messages.take().or_else(|| request.messages.take());
        }
    }

    //==============================================================================================
    // Function Name: finish
    //   Description: Hand over the messages.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn finish(&self) -> Outcome<Vec<Message>> {
        Outcome::Some(self.messages.clone().unwrap_or_default())
    }
}

//==================================================================================================
// Functions
//==================================================================================================
//==================================================================================================
// Function Name: get_number
//   Description: Get the number of a box without its text.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn get_number(focused: &Option<(usize, String)>) -> Option<usize> {
    focused.as_ref().map(|(number, _)| *number)
}

//==================================================================================================
// Function Name: publish
//   Description: Hand messages to the program.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn publish<Message>(messages: Vec<Message>, shell: &mut Shell<'_, Message>) {
    for message in messages {
        shell.publish(message);
    }
}
