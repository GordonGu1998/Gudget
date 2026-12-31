//==================================================================================================
// Import
//==================================================================================================
// Import the Cell Which Notes a Choice=============================================================
use std::cell::Cell;

// Import Components from the Iced Library==========================================================
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Quad, Renderer as _};
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Overlay, Shell, Widget, overlay};
use iced::keyboard::{self, Key, key::Named};
use iced::widget::button;
use iced::{Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, Vector};
use iced::{mouse, window};

// Import the Keys and the Steps of the Tab Key=====================================================
use crate::event::{is_press, is_tab};
use crate::focus::{Edit, Part};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Gap between a Trigger and Its Open Card===============================================
const CARD_GAP: f32 = 4.0;

//==================================================================================================
// Options
//==================================================================================================
// Declare What Closes an Open Card Next to Escape and a Press on Another Place=====================
pub enum Closing<Message> {
    // Close on Every Choice and on a Shortcut or When the Window Is Left===========================
    Menu,

    // Close Like a Menu and Be as Wide as the Trigger and as High as the Window Allows=============
    List,

    // Close Only on the Messages Which End the Choice==============================================
    Picker(fn(&Message) -> bool),
}

impl<Message> Clone for Closing<Message> {
    //==============================================================================================
    // Function Name: clone
    //   Description: Copy the rule for any message.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn clone(&self) -> Self {
        *self
    }
}

impl<Message> Copy for Closing<Message> {}

//==================================================================================================
// Types
//==================================================================================================
// Define How a Card Confirms Its Open Text Box When the Program Asks for It========================
type Answer<Message> = fn(&mut Edit, &mut Part<'_, '_, Message>, &mut dyn Operation);

//==================================================================================================
// State
//==================================================================================================
// Declare a Trigger with the Card It Opens=========================================================
pub struct Popover<'a, Message> {
    // Define the Trigger and the Card==============================================================
    children: [Element<'a, Message>; 2],

    // Define the Look of the Trigger for an Open or a Closed Card==================================
    get_style: fn(&Theme, button::Status, bool) -> button::Style,

    // Define When the Card Closes==================================================================
    closing: Closing<Message>,

    // Define How the Card Confirms a Text Box If It Has One========================================
    answer: Option<Answer<Message>>,
}

// Declare What the Trigger Remembers between Two Views=============================================
#[derive(Default)]
struct PopoverState {
    // Define Whether the Card Is Open==============================================================
    is_open: bool,

    // Define Whether the Mouse Is over the Button==================================================
    is_hovered: bool,

    // Define the Text Being Typed in the Card======================================================
    edit: Edit,

    // Define the Size of the Window around an Open Card============================================
    window: Size,
}

// Declare the Open Card Floating above the Page====================================================
struct OpenCard<'a, 'b, Message> {
    // Define the Content with Its State============================================================
    content: &'b mut Element<'a, Message>,

    // Define the State of the Content==============================================================
    tree: &'b mut Tree,

    // Define Whether the Card Is Still Open and When It Closes=====================================
    is_open: &'b mut bool,

    // Define the Ways to Close the Card============================================================
    closing: Closing<Message>,

    // Define How the Card Confirms a Text Box If It Has One========================================
    answer: Option<Answer<Message>>,

    // Define What the User Changes in a Text Box of the Card=======================================
    edit: &'b mut Edit,

    // Define the Place of the Trigger in the Window================================================
    trigger: Rectangle,

    // Define the Size of the Window around the Card================================================
    window: &'b mut Size,
}

//==================================================================================================
// Implementation
//==================================================================================================
impl<'a, Message: 'static> Popover<'a, Message> {
    //==============================================================================================
    // New Structure
    //==============================================================================================
    pub fn new(
        trigger: Element<'a, Message>,
        content: Element<'a, Message>,
        get_style: fn(&Theme, button::Status, bool) -> button::Style,
        closing: Closing<Message>,
    ) -> Self {
        Self {
            children: [trigger, content],
            get_style,
            closing,
            answer: Some(Edit::answer),
        }
    }
}

impl<'a, Message> Popover<'a, Message> {
    //==============================================================================================
    // Function Name: new_list
    //   Description: Open a list of options which has no text box to confirm.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    pub fn new_list(
        trigger: Element<'a, Message>,
        content: Element<'a, Message>,
        get_style: fn(&Theme, button::Status, bool) -> button::Style,
    ) -> Self {
        Self {
            children: [trigger, content],
            get_style,
            closing: Closing::List,
            answer: None,
        }
    }
}

//==================================================================================================
// Widget Logic
//==================================================================================================
impl<'a, Message: 'a> Widget<Message, Theme, Renderer> for Popover<'a, Message> {
    //==============================================================================================
    // Function Name: tag
    //   Description: Mark the state as the one of a popover.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<PopoverState>()
    }

    //==============================================================================================
    // Function Name: state
    //   Description: Start with a closed card.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn state(&self) -> tree::State {
        tree::State::new(PopoverState::default())
    }

    //==============================================================================================
    // Function Name: children
    //   Description: Define the state trees of the trigger and the card.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn children(&self) -> Vec<Tree> {
        self.children.iter().map(Tree::new).collect()
    }

    //==============================================================================================
    // Function Name: diff
    //   Description: Update the state trees of the trigger and the card.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.children);
    }

    //==============================================================================================
    // Function Name: size
    //   Description: Take the size of the trigger.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn size(&self) -> Size<Length> {
        self.children[0].as_widget().size()
    }

    //==============================================================================================
    // Function Name: layout
    //   Description: Lay out the trigger alone since the card floats above the page.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let [trigger, _] = &mut self.children;
        let node = trigger
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits);
        layout::Node::with_children(node.size(), vec![node])
    }

    //==============================================================================================
    // Function Name: operate
    //   Description: Pass an operation to the trigger.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        for (trigger, part) in self.children.iter_mut().zip(layout.children()) {
            trigger
                .as_widget_mut()
                .operate(&mut tree.children[0], part, renderer, operation);
        }
    }

    //==============================================================================================
    // Function Name: update
    //   Description: Open or close the card on a press and redraw when the cursor comes or goes.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        // Pass Every Event Except a Press to the Trigger===========================================
        if !is_press(event) {
            for (trigger, part) in self.children.iter_mut().zip(layout.children()) {
                trigger.as_widget_mut().update(
                    &mut tree.children[0],
                    event,
                    part,
                    cursor,
                    renderer,
                    clipboard,
                    shell,
                    viewport,
                );
            }
        }

        // Open or Close the Card on a Press========================================================
        let state = tree.state.downcast_mut::<PopoverState>();
        let is_hovered = cursor.is_over(layout.bounds());
        if is_hovered != state.is_hovered {
            state.is_hovered = is_hovered;
            shell.request_redraw();
        }
        if is_hovered && is_press(event) {
            state.is_open = !state.is_open;
            shell.capture_event();
            shell.request_redraw();
        }
    }

    //==============================================================================================
    // Function Name: mouse_interaction
    //   Description: Show the pointer of a button over the trigger.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        if cursor.is_over(layout.bounds()) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::None
        }
    }

    //==============================================================================================
    // Function Name: draw
    //   Description: Draw the trigger in its look for a card that is open or closed.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<PopoverState>();
        let status = if cursor.is_over(layout.bounds()) {
            button::Status::Hovered
        } else {
            button::Status::Active
        };
        let look = (self.get_style)(theme, status, state.is_open);
        if let Some(background) = look.background {
            let quad = Quad {
                bounds: layout.bounds(),
                border: look.border,
                shadow: look.shadow,
                snap: look.snap,
            };
            renderer.fill_quad(quad, background);
        }
        let style = renderer::Style {
            text_color: look.text_color,
        };
        for (trigger, part) in self.children.iter().zip(layout.children()) {
            trigger.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                &style,
                part,
                cursor,
                viewport,
            );
        }
    }

    //==============================================================================================
    // Function Name: overlay
    //   Description: Float the card above the page while it is open.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        _renderer: &Renderer,
        _viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let state = tree.state.downcast_mut::<PopoverState>();
        if !state.is_open {
            return None;
        }
        let [_, content] = &mut self.children;
        Some(overlay::Element::new(Box::new(OpenCard {
            content,
            tree: &mut tree.children[1],
            is_open: &mut state.is_open,
            trigger: layout.bounds() + translation,
            closing: self.closing,
            answer: self.answer,
            edit: &mut state.edit,
            window: &mut state.window,
        })))
    }
}

//==================================================================================================
// Overlay Logic
//==================================================================================================
impl<Message> Overlay<Message, Theme, Renderer> for OpenCard<'_, '_, Message> {
    //==============================================================================================
    // Function Name: layout
    //   Description: Place the card below the trigger or above it where the window ends.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn layout(&mut self, renderer: &Renderer, bounds: Size) -> layout::Node {
        *self.window = bounds;
        let mut limits = layout::Limits::new(Size::ZERO, bounds);
        if matches!(self.closing, Closing::List) {
            let above = self.trigger.y;
            let below = bounds.height - above - self.trigger.height;
            limits = limits
                .max_width(self.trigger.width)
                .max_height((above.max(below) - CARD_GAP * 2.0).max(0.0));
        }
        let node = self
            .content
            .as_widget_mut()
            .layout(self.tree, renderer, &limits);
        let size = node.size();
        let left = self.trigger.x.min(bounds.width - size.width).max(0.0);
        let below = self.trigger.y + self.trigger.height + CARD_GAP;
        let above = self.trigger.y - CARD_GAP - size.height;
        let top = if below + size.height > bounds.height && above >= 0.0 {
            above
        } else {
            below
        };
        node.move_to(Point::new(left, top))
    }

    //==============================================================================================
    // Function Name: operate
    //   Description: Pass an operation to the card.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn operate(&mut self, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        self.content
            .as_widget_mut()
            .operate(self.tree, layout, renderer, operation);
        let mut part = Part {
            content: self.content,
            tree: self.tree,
            layout,
            renderer,
        };
        if let Some(answer) = self.answer {
            answer(self.edit, &mut part, operation);
        }
    }

    //==============================================================================================
    // Function Name: update
    //   Description: Pass an event to the card and close it when it is done.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        // Ignore the Events Left After the Card Closed=============================================
        if !*self.is_open {
            return;
        }

        // Note the Text of a Box before It Changes=================================================
        let mut part = Part {
            content: self.content,
            tree: self.tree,
            layout,
            renderer,
        };
        self.edit.prepare(event, cursor, &mut part, shell);

        // Pass the Event to the Card and Note a Choice=============================================
        let mut messages = Vec::new();
        let mut inner = Shell::new(&mut messages);
        self.content.as_widget_mut().update(
            self.tree,
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            &mut inner,
            &layout.bounds(),
        );
        let closing = self.closing;
        let is_chosen = Cell::new(false);
        shell.merge(inner, |message| {
            let is_last = match closing {
                Closing::Menu | Closing::List => true,
                Closing::Picker(is_last) => is_last(&message),
            };
            is_chosen.set(is_chosen.get() || is_last);
            message
        });

        // Keep the Tab Key in the Card Where It Confirms a Changed Text============================
        let mut part = Part {
            content: self.content,
            tree: self.tree,
            layout,
            renderer,
        };
        self.edit.finish(event, &mut part, shell);
        self.edit.watch(event, &mut part, shell);
        if is_tab(event).is_some() {
            shell.capture_event();
        }

        // Close on Escape or a Press Elsewhere and a Menu on a Shortcut or Another Window Too======
        let is_menu = matches!(closing, Closing::Menu | Closing::List);
        let is_left = match event {
            Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) => match key {
                Key::Named(Named::Escape) => {
                    shell.capture_event();
                    true
                }
                Key::Character(_) => is_menu,
                _ => false,
            },
            Event::Window(window::Event::Unfocused) => is_menu,
            _ => {
                is_press(event) && !cursor.is_over(layout.bounds()) && !cursor.is_over(self.trigger)
            }
        };
        if is_chosen.get() || is_left {
            *self.is_open = false;
            shell.request_redraw();
        }
    }

    //==============================================================================================
    // Function Name: mouse_interaction
    //   Description: Take the pointer of the card and hide the cursor from the page below.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        if !*self.is_open || !cursor.is_over(layout.bounds()) {
            return mouse::Interaction::None;
        }
        self.content
            .as_widget()
            .mouse_interaction(self.tree, layout, cursor, &layout.bounds(), renderer)
            .max(mouse::Interaction::Idle)
    }

    //==============================================================================================
    // Function Name: draw
    //   Description: Draw the card.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        self.content.as_widget().draw(
            self.tree,
            renderer,
            theme,
            style,
            layout,
            cursor,
            &layout.bounds(),
        );
        self.edit
            .draw(renderer, theme, Rectangle::with_size(*self.window));
    }
}
