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
use iced::time::Instant;
use iced::{Element, Event, Point, Rectangle, Renderer, Theme, Vector, mouse, window};

// Import the Keys and Presses======================================================================
use crate::event::{get_enter, get_text_event, is_key, is_press, is_release, is_tab, is_typing};

// Import the Signs of a Text Box===================================================================
use crate::fonts::{REGULAR, get_text_width};
use crate::sign::{Mark, Sign};
use crate::sizes::FORM_TEXT_SIZE;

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
    // Define the Place of the Area in the Window===================================================
    bounds: Rectangle,

    // Define the Place of the Whole Content========================================================
    content_bounds: Rectangle,

    // Define the Distance It Is Scrolled By========================================================
    translation: Vector,
}

// Declare a Text Box with the Scrolled Parts around It from Outside to Inside======================
struct TextBox {
    // Define the Place of the Box in the Window====================================================
    bounds: Rectangle,

    // Define the Scroll Areas around the Box=======================================================
    areas: Vec<usize>,

    // Define the Text in the Box===================================================================
    text: String,
}

// Declare the Text Boxes and the Scrolled Parts Found in the Order of the Window===================
#[derive(Default)]
struct Survey {
    // Define the Scroll Areas Found================================================================
    areas: Vec<ScrollArea>,

    // Define the Text Boxes Found==================================================================
    boxes: Vec<TextBox>,

    // Define the Box with the Cursor===============================================================
    focused: Option<usize>,

    // Define the Scrolled Parts around the Widget Visited Now and the One About to Be Entered======
    open: Vec<usize>,

    // Define the Scroll Area Being Entered=========================================================
    entered: Option<usize>,

    // Define the Text of the Box Visited Now and Whether a Layer inside Follows the Texts Itself===
    text: Option<String>,

    // Define Whether a Layer Lies on Top===========================================================
    has_layer: bool,
}

// Declare What a Layer Shows an Operation to Be Found==============================================
pub struct Layer;

// Declare What Changes in the Window by the Number of the Box and of the Scrolled Part=============
#[derive(Default)]
struct Change {
    // Define the Distances to Scroll by Area=======================================================
    steps: Vec<(usize, Vector)>,

    // Define the Box That Gets the Cursor==========================================================
    focus: Option<usize>,

    // Define the Box Whose Text Is Selected========================================================
    select: Option<usize>,

    // Define the Number of Boxes and of Scrolled Parts Visited So Far==============================
    num_box: usize,

    // Define the Number of Areas Seen So Far=======================================================
    num_area: usize,
}

// Declare the Content of a Layer with What Is Needed to Reach Its Boxes============================
pub struct Part<'p, 'a, Message> {
    // Define the Content under the Layer===========================================================
    pub content: &'p mut Element<'a, Message>,

    // Define the State of the Content==============================================================
    pub tree: &'p mut Tree,

    // Define the Layout of the Content=============================================================
    pub layout: Layout<'p>,

    // Define the Renderer That Measures Texts======================================================
    pub renderer: &'p Renderer,
}

// Declare What the User Changes in a Text Box and Has Not Confirmed================================
#[derive(Default)]
pub struct Edit {
    // Define the Number of the Box and Its Text before the First Key===============================
    before: Option<(usize, String)>,

    // Define Whether the Program Waits for the User to Confirm the Text of the Box=================
    is_awaited: bool,

    // Define the Texts Sent to the Program and the Ones It Has Answered============================
    sent: Option<Sent>,

    // Define the Answers the Boxes Still Show======================================================
    answers: Vec<Answer>,

    // Define the Signs on the Screen===============================================================
    marks: Vec<Mark>,
}

// Declare a Text Sent to the Program with the Number of Boxes in the Window========================
struct Sent {
    // Define the Number of the Box=================================================================
    number: usize,

    // Define the Number of Boxes on the Page=======================================================
    count: usize,

    // Define the Text before the User Typed========================================================
    before: String,

    // Define the Text the User Typed===============================================================
    typed: String,

    // Define Whether the Window Still Shows the Same Page for Certain==============================
    is_certain: bool,
}

// Declare the Sign a Box Got for Its Text at a Time================================================
struct Answer {
    // Define the Number of the Box=================================================================
    number: usize,

    // Define the Number of Boxes on the Page=======================================================
    count: usize,

    // Define the Text When the Box Answered========================================================
    text: String,

    // Define the Sign the Box Shows================================================================
    sign: Sign,

    // Define the Time the Sign Appeared============================================================
    since: Instant,
}

// Declare What a Layer Hands to a Program Which Confirms a Text by Itself==========================
struct Request<Message> {
    // Define Whether an Open Box Must Be Confirmed=================================================
    is_wanted: Option<bool>,

    // Define the Messages the Box Sends============================================================
    messages: Option<Vec<Message>>,
}

// Declare the Question of the Program with the Messages It Has Got=================================
pub struct Confirm<Message> {
    // Define the Messages Waiting to Be Sent=======================================================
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
        let TextBox { bounds, areas, .. } = &self.boxes[index];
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

    //==============================================================================================
    // Function Name: get_place
    //   Description: Get the place of a box on the screen and its visible part.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn get_place(&self, index: usize) -> Option<(Rectangle, Rectangle)> {
        let TextBox { bounds, areas, .. } = self.boxes.get(index)?;
        let (mut place, mut clip) = (*bounds, *bounds);
        for &number in areas.iter().rev() {
            let area = &self.areas[number];
            place = place - area.translation;
            clip = (clip - area.translation).intersection(&area.bounds)?;
        }
        Some((place, clip))
    }

    //==============================================================================================
    // Function Name: get_mark
    //   Description: Get a sign on a box unless the page is scrolled away from it.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn get_mark(&self, index: usize, sign: Sign, opacity: f32) -> Option<Mark> {
        let (bounds, clip) = self.get_place(index)?;
        let text = get_plain_text(&self.boxes[index].text);
        Some(Mark {
            sign,
            bounds,
            clip,
            text_width: get_text_width(&text, FORM_TEXT_SIZE, REGULAR),
            opacity,
        })
    }

    //==============================================================================================
    // Function Name: get_focused
    //   Description: Get the number and the text of the box with the cursor.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn get_focused(&self) -> Option<(usize, String)> {
        let number = self.focused?;
        Some((number, self.boxes[number].text.clone()))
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
            text: self.text.take().unwrap_or_default(),
        });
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
    // Function Name: custom
    //   Description: Note a layer inside.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Any) {
        self.has_layer |= state.is::<Layer>();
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
    // Function Name: survey
    //   Description: Find the text boxes and the scrolled parts.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn survey(&mut self) -> Survey {
        let mut survey = Survey::default();
        self.operate(&mut survey);
        survey
    }

    //==============================================================================================
    // Function Name: get_focused
    //   Description: Get the number and the text of the box with the cursor.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn get_focused(&mut self) -> Option<(usize, String)> {
        self.survey().get_focused()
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
        let survey = self.survey();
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
        let place = self.survey().get_place(number);
        place.is_some_and(|(_, clip)| cursor.is_over(clip))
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
        // Remove the Note on a Wrong Text with the Next Press or Key===============================
        if is_press(event) || is_typing(event) {
            self.answers.retain(|answer| answer.sign == Sign::Confirmed);
        }

        // Confirm the Text of a Box Left by a Press Elsewhere======================================
        if is_press(event) {
            if let Some((number, _)) = self.before
                && !part.is_over(number, cursor)
            {
                publish(self.confirm(part), shell);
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
                // Ask the Box Whether It Has an Answer for the Enter Key without Passing It On=====
                self.is_awaited = focused.is_some() && !part.send(&get_enter()).is_empty();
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
            self.note(part);
            self.before = None;
        }

        // Doubt the Page after a Release Which May Open Another One================================
        if is_release(event)
            && let Some(sent) = &mut self.sent
        {
            sent.is_certain = false;
        }

        // Leave the Tab Key to a Widget Which Has Used It==========================================
        let Some(is_back) = is_tab(event) else {
            return;
        };
        if shell.is_event_captured() {
            self.before = None;
            return;
        }

        // Confirm the Text and Move to Another Box=================================================
        publish(self.confirm(part), shell);
        self.before = None;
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
                request.messages = Some(self.confirm(part));
                operation.custom(None, bounds, &mut request);
                self.before = None;
            }

            // Forget the Text Which a Layer inside This One Has Confirmed==========================
            Some(false) => self.before = None,
            _ => {}
        }
    }

    //==============================================================================================
    // Function Name: confirm
    //   Description: Let the box confirm a changed text and get its messages.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn confirm<Message>(&mut self, part: &mut Part<'_, '_, Message>) -> Vec<Message> {
        if !self.is_changed(part) {
            return Vec::new();
        }
        self.note(part);
        part.send(&get_enter())
    }

    //==============================================================================================
    // Function Name: note
    //   Description: Note a changed text the program is about to get.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn note<Message>(&mut self, part: &mut Part<'_, '_, Message>) {
        let survey = part.survey();
        if let Some(((number, before), (focused, typed))) =
            self.before.as_ref().zip(survey.get_focused())
            && self.is_awaited
            && *number == focused
            && *before != typed
        {
            self.sent = Some(Sent {
                number: focused,
                count: survey.boxes.len(),
                before: get_plain_text(before),
                typed: get_plain_text(&typed),
                is_certain: true,
            });
        }
    }

    //==============================================================================================
    // Function Name: watch
    //   Description: Find the signs to draw before each picture of the window.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    pub fn watch<Message>(
        &mut self,
        event: &Event,
        part: &mut Part<'_, '_, Message>,
        shell: &mut Shell<'_, Message>,
    ) {
        let Event::Window(window::Event::RedrawRequested(now)) = event else {
            return;
        };
        self.marks.clear();
        if self.before.is_none() && self.sent.is_none() && self.answers.is_empty() {
            return;
        }

        // Leave the Signs to a Layer inside========================================================
        let survey = part.survey();
        let sent = self.sent.take();
        if survey.has_layer {
            self.answers.clear();
            return;
        }

        // Judge the Text the Program Has Answered==================================================
        let count = survey.boxes.len();
        if let Some(sent) = sent
            && sent.count == count
        {
            let text = survey.boxes[sent.number].text.clone();
            let sign = Sign::judge(&sent.before, &sent.typed, &get_plain_text(&text));
            if sent.is_certain || sign == Sign::Confirmed {
                self.answers.push(Answer {
                    number: sent.number,
                    count,
                    text,
                    sign,
                    since: *now,
                });
            }
        }

        // Show the Answers Until They Are Old or Their Box Has Another Text========================
        let mut marks = Vec::new();
        self.answers.retain(|answer| {
            let is_there = answer.count == count && survey.boxes[answer.number].text == answer.text;
            let Some((opacity, next)) = answer.sign.get_opacity(answer.since, *now) else {
                return false;
            };
            if is_there {
                shell.request_redraw_at(next);
                marks.extend(survey.get_mark(answer.number, answer.sign.clone(), opacity));
            }
            is_there
        });

        // Show That a Changed Text Waits===========================================================
        if let Some((number, _)) = self.before
            && self.is_awaited
            && self.is_changed(part)
        {
            marks.extend(survey.get_mark(number, Sign::Waiting, 1.0));
        }
        self.marks = marks;
    }

    //==============================================================================================
    // Function Name: draw
    //   Description: Draw the signs over the text boxes.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    pub fn draw(&self, renderer: &mut Renderer, theme: &Theme, window: Rectangle) {
        for mark in &self.marks {
            mark.draw(renderer, theme, window);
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

//==================================================================================================
// Function Name: get_plain_text
//   Description: Get the text of a box which is none for a hint.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn get_plain_text(text: &str) -> String {
    if text.ends_with(HINT_MARK) {
        String::new()
    } else {
        text.to_owned()
    }
}
