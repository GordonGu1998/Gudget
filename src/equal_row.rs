//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree};
use iced::advanced::{Clipboard, Shell, Widget, overlay};
use iced::{Element, Event, Length, Rectangle, Size, Vector, mouse};

//==================================================================================================
// State
//==================================================================================================
// Declare the Structure EqualRow===================================================================
pub struct EqualRow<'a, Message, Theme, Renderer> {
    // Define the Parts from Left to Right==========================================================
    children: Vec<Element<'a, Message, Theme, Renderer>>,

    // Define the Narrowest Width of a Part=========================================================
    min_width: f32,
}

//==================================================================================================
// Implementation
//==================================================================================================
impl<'a, Message, Theme, Renderer> EqualRow<'a, Message, Theme, Renderer> {
    //==============================================================================================
    // New Structure
    //==============================================================================================
    pub fn new(children: Vec<Element<'a, Message, Theme, Renderer>>, min_width: f32) -> Self {
        Self {
            children,
            min_width,
        }
    }
}

//==================================================================================================
// Widget Logic
//==================================================================================================
impl<Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for EqualRow<'_, Message, Theme, Renderer>
where
    Renderer: renderer::Renderer,
{
    //==============================================================================================
    // Function Name: children
    //   Description: Define the state trees of the parts.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn children(&self) -> Vec<Tree> {
        self.children.iter().map(Tree::new).collect()
    }

    //==============================================================================================
    // Function Name: diff
    //   Description: Update the state trees of the parts.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.children);
    }

    //==============================================================================================
    // Function Name: size
    //   Description: Take only the room of the parts.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    //==============================================================================================
    // Function Name: layout
    //   Description: Give every part the width of the widest one.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        // Measure the Parts with the Fonts in Use==================================================
        let natural = layout::Limits::with_compression(
            Size::ZERO,
            Size::new(f32::INFINITY, limits.max().height),
            Size::new(true, true),
        );
        let mut width = self.min_width;
        for (child, state) in self.children.iter_mut().zip(&mut tree.children) {
            let node = child.as_widget_mut().layout(state, renderer, &natural);
            width = width.max(node.size().width.ceil());
        }

        // Place the Parts Side by Side=============================================================
        let equal = layout::Limits::with_compression(
            Size::new(width, 0.0),
            Size::new(width, limits.max().height),
            Size::new(false, true),
        );
        let mut size = Size::ZERO;
        let mut nodes = Vec::with_capacity(self.children.len());
        for (child, state) in self.children.iter_mut().zip(&mut tree.children) {
            let node = child.as_widget_mut().layout(state, renderer, &equal);
            size.height = size.height.max(node.size().height);
            nodes.push(node.move_to((size.width, 0.0)));
            size.width += width;
        }
        layout::Node::with_children(size, nodes)
    }

    //==============================================================================================
    // Function Name: operate
    //   Description: Pass an operation to the parts.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            for ((child, state), part) in self
                .children
                .iter_mut()
                .zip(&mut tree.children)
                .zip(layout.children())
            {
                child
                    .as_widget_mut()
                    .operate(state, part, renderer, operation);
            }
        });
    }

    //==============================================================================================
    // Function Name: update
    //   Description: Pass an event to the parts.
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
        for ((child, state), part) in self
            .children
            .iter_mut()
            .zip(&mut tree.children)
            .zip(layout.children())
        {
            child.as_widget_mut().update(
                state, event, part, cursor, renderer, clipboard, shell, viewport,
            );
        }
    }

    //==============================================================================================
    // Function Name: mouse_interaction
    //   Description: Take the pointer shape of the part under the cursor.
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
        self.children
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
            .map(|((child, state), part)| {
                child
                    .as_widget()
                    .mouse_interaction(state, part, cursor, viewport, renderer)
            })
            .max()
            .unwrap_or_default()
    }

    //==============================================================================================
    // Function Name: draw
    //   Description: Draw the parts.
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
        for ((child, state), part) in self
            .children
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
        {
            child
                .as_widget()
                .draw(state, renderer, theme, style, part, cursor, viewport);
        }
    }

    //==============================================================================================
    // Function Name: overlay
    //   Description: Open the overlays of the parts above the page.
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
        overlay::from_children(
            &mut self.children,
            tree,
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

// Convert the Equal Row into an Element============================================================
impl<'a, Message, Theme, Renderer> From<EqualRow<'a, Message, Theme, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Renderer: renderer::Renderer + 'a,
    Message: 'a,
    Theme: 'a,
{
    //==============================================================================================
    // Function Name: from
    //   Description: Convert the equal row into a widget element.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn from(equal_row: EqualRow<'a, Message, Theme, Renderer>) -> Self {
        Element::new(equal_row)
    }
}
