//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree};
use iced::advanced::{Clipboard, Shell, Widget, input_method, overlay, renderer};
use iced::keyboard::{self, Key, key::Named};
use iced::{Element, Event, Length, Rectangle, Renderer, Size, Theme, Vector, mouse};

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
impl<Message: Clone> Widget<Message, Theme, Renderer> for KeyLayer<'_, Message> {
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
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        for part in layout.children() {
            self.content
                .as_widget_mut()
                .operate(&mut tree.children[0], part, renderer, operation);
        }
    }

    //==============================================================================================
    // Function Name: update
    //   Description: Keep the keys from a covered layer and answer a dialog by Enter or Escape.
    //     Edit Date: Dec 30th, 2026.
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

        // Pass the Event to the Content============================================================
        for part in layout.children() {
            self.content.as_widget_mut().update(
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
    //     Edit Date: Dec 30th, 2026.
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
// Function Name: is_typing
//   Description: Check whether an event writes into a text box or moves its cursor.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn is_typing(event: &Event) -> bool {
    matches!(
        event,
        Event::Keyboard(keyboard::Event::KeyPressed { .. })
            | Event::InputMethod(input_method::Event::Preedit(..) | input_method::Event::Commit(_))
    )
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

impl<'a, Message: Clone + 'a> From<KeyLayer<'a, Message>> for Element<'a, Message> {
    //==============================================================================================
    // Function Name: from
    //   Description: Convert the layer into an element of the interface.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn from(layer: KeyLayer<'a, Message>) -> Self {
        Self::new(layer)
    }
}
