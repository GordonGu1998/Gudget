//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget, overlay, renderer};
use iced::keyboard::{self, Key, key::Named};
use iced::{Element, Event, Length, Rectangle, Renderer, Size, Theme, Vector, mouse};

// Import the Steps of the Tab Key==================================================================
use crate::event::is_typing;
use crate::focus::{Edit, Layer, Part};

//==================================================================================================
// State
//==================================================================================================
// Declare a Layer of the Window Which Decides What Its Keys Do=====================================
pub struct KeyLayer<'a, Message> {
    // Define the Content of the Layer==============================================================
    content: Element<'a, Message>,

    // Define Whether a Dialog above the Layer Takes the Keys Away==================================
    is_covered: bool,

    // Define the Messages of the Enter Key and of the Escape Key===================================
    on_enter: Option<Message>,

    // Define the Message Sent by the Escape Key====================================================
    on_escape: Option<Message>,
}

//==================================================================================================
// Implementation
//==================================================================================================
impl<'a, Message> KeyLayer<'a, Message> {
    //==============================================================================================
    // Function Name: covered
    //   Description: Wrap a layer which gets no typing while a dialog covers it.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    pub fn covered(content: Element<'a, Message>, is_covered: bool) -> Self {
        Self {
            content,
            is_covered,
            on_enter: None,
            on_escape: None,
        }
    }

    //==============================================================================================
    // Function Name: answered
    //   Description: Wrap a dialog whose Enter key and Escape key send a message.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    pub fn answered(
        content: Element<'a, Message>,
        on_enter: Option<Message>,
        on_escape: Option<Message>,
    ) -> Self {
        Self {
            content,
            is_covered: false,
            on_enter,
            on_escape,
        }
    }
}

//==================================================================================================
// Widget Logic
//==================================================================================================
impl<Message: Clone + 'static> Widget<Message, Theme, Renderer> for KeyLayer<'_, Message> {
    //==============================================================================================
    // Function Name: tag
    //   Description: Tell that the layer keeps a state.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Edit>()
    }

    //==============================================================================================
    // Function Name: state
    //   Description: Start without a changed text.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn state(&self) -> tree::State {
        tree::State::new(Edit::default())
    }

    //==============================================================================================
    // Function Name: children
    //   Description: Define the state tree of the content.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    //==============================================================================================
    // Function Name: diff
    //   Description: Update the state tree of the content.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    //==============================================================================================
    // Function Name: size
    //   Description: Take the size of the content.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    //==============================================================================================
    // Function Name: layout
    //   Description: Lay out the content alone.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let content = self.content.as_widget_mut();
        let node = content.layout(&mut tree.children[0], renderer, limits);
        layout::Node::with_children(node.size(), vec![node])
    }

    //==============================================================================================
    // Function Name: operate
    //   Description: Pass an operation to the content.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        for layout in layout.children() {
            let content = &mut self.content;
            let child = &mut tree.children[0];
            content
                .as_widget_mut()
                .operate(child, layout, renderer, operation);

            // Confirm a Changed Text for a Program Which Asks for It===============================
            let mut part = Part {
                content,
                tree: child,
                layout,
                renderer,
            };
            let edit = tree.state.downcast_mut::<Edit>();
            edit.answer(&mut part, operation);
            operation.custom(None, layout.bounds(), &mut Layer);
        }
    }

    //==============================================================================================
    // Function Name: update
    //   Description: Keep the keys from a covered layer and act on Tab Enter and Escape.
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
        // Leave the Typing for the Shortcuts of the Program While the Layer Is Covered=============
        if self.is_covered && is_typing(event) {
            return;
        }

        // Pass the Event to the Content and Confirm a Changed Text with the Tab Key================
        let edit = tree.state.downcast_mut::<Edit>();
        for layout in layout.children() {
            let mut part = Part {
                content: &mut self.content,
                tree: &mut tree.children[0],
                layout,
                renderer,
            };
            edit.prepare(event, cursor, &mut part, shell);
            part.content.as_widget_mut().update(
                part.tree, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
            edit.finish(event, &mut part, shell);
            edit.watch(event, &mut part, shell);
        }

        // Send the Answer of a New Press of Enter or Escape========================================
        let answer = match get_plain_key(event) {
            Some(Named::Enter) => &self.on_enter,
            Some(Named::Escape) => &self.on_escape,
            _ => &None,
        };
        if let Some(message) = answer
            && !shell.is_event_captured()
        {
            shell.publish(message.clone());
            shell.capture_event();
        }
    }

    //==============================================================================================
    // Function Name: mouse_interaction
    //   Description: Take the pointer of the content.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        layout
            .children()
            .map(|part| {
                self.content.as_widget().mouse_interaction(
                    &tree.children[0],
                    part,
                    cursor,
                    viewport,
                    renderer,
                )
            })
            .max()
            .unwrap_or_default()
    }

    //==============================================================================================
    // Function Name: draw
    //   Description: Draw the content.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        for part in layout.children() {
            self.content.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                part,
                cursor,
                viewport,
            );
        }
        let edit = tree.state.downcast_ref::<Edit>();
        edit.draw(renderer, theme, layout.bounds());
    }

    //==============================================================================================
    // Function Name: overlay
    //   Description: Show what floats above the content unless a dialog covers it.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        if self.is_covered {
            return None;
        }
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout.children().next()?,
            renderer,
            viewport,
            translation,
        )
    }
}

//==================================================================================================
// Function Name: get_plain_key
//   Description: Get the named key of a new press without a modifier.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_plain_key(event: &Event) -> Option<Named> {
    match event {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(named),
            modifiers,
            repeat: false,
            ..
        }) if modifiers.is_empty() => Some(*named),
        _ => None,
    }
}

impl<'a, Message: Clone + 'static> From<KeyLayer<'a, Message>> for Element<'a, Message> {
    //==============================================================================================
    // Function Name: from
    //   Description: Convert the layer into an element of the interface.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn from(layer: KeyLayer<'a, Message>) -> Self {
        Self::new(layer)
    }
}
