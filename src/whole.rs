//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Id, Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget, overlay};
use iced::{Element, Event, Length, Rectangle, Size, Vector, mouse};
use std::any::Any;

// Import the Width below Which a Form Is Measured==================================================
use crate::sizes::FORM_MIN_WIDTH;

//==================================================================================================
// State
//==================================================================================================
// Declare the Width the Content Needs to Stay Whole================================================
#[derive(Debug, Clone, Copy, Default)]
struct Need(f32);

// Declare the Structure Whole======================================================================
pub struct Whole<'a, Message, Theme, Renderer> {
    // Define the Content===========================================================================
    content: Element<'a, Message, Theme, Renderer>,

    // Define How the Needed Width Follows from the Content on One Line=============================
    get_need: fn(&layout::Node) -> f32,
}

// Declare the Search for the Content with the Least Room to Spare==================================
#[derive(Debug, Default)]
struct SpareSearch {
    // Define the Least Room Found==================================================================
    spare: Option<f32>,
}

//==================================================================================================
// Implementation
//==================================================================================================
impl<'a, Message, Theme, Renderer> Whole<'a, Message, Theme, Renderer> {
    //==============================================================================================
    // New Structure
    //==============================================================================================
    pub fn new(content: impl Into<Element<'a, Message, Theme, Renderer>>) -> Self {
        Self {
            content: content.into(),
            get_need: |node| node.size().width,
        }
    }

    //==============================================================================================
    // Function Name: new_header
    //   Description: Measure a title in the middle between two ends of equal width.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    pub fn new_header(content: impl Into<Element<'a, Message, Theme, Renderer>>) -> Self {
        Self {
            content: content.into(),
            get_need: |node| {
                let get_width = |part: usize| {
                    let part = node.children().get(part);
                    part.map_or(0.0, |part| part.size().width)
                };
                get_width(1) + 2.0 * get_width(0).max(get_width(2))
            },
        }
    }
}

impl Operation for SpareSearch {
    //==============================================================================================
    // Function Name: traverse
    //   Description: Search all parts of the page.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    //==============================================================================================
    // Function Name: custom
    //   Description: Keep the least room to spare of all contents.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn custom(&mut self, _id: Option<&Id>, bounds: Rectangle, state: &mut dyn Any) {
        if let Some(Need(need)) = state.downcast_ref::<Need>() {
            let spare = bounds.width - need;
            self.spare = Some(self.spare.map_or(spare, |least| least.min(spare)));
        }
    }
}

//==================================================================================================
// Function Name: get_spare_width
//   Description: Get the width a page can lose before a control in it is squeezed.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
pub fn get_spare_width<Message, Theme, Renderer>(
    page: &mut Element<'_, Message, Theme, Renderer>,
    tree: &mut Tree,
    node: &layout::Node,
    renderer: &Renderer,
) -> f32
where
    Renderer: renderer::Renderer,
{
    let mut search = SpareSearch::default();
    page.as_widget_mut()
        .operate(tree, Layout::new(node), renderer, &mut search);
    search.spare.unwrap_or(0.0)
}

//==================================================================================================
// Widget Logic
//==================================================================================================
impl<Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for Whole<'_, Message, Theme, Renderer>
where
    Renderer: renderer::Renderer,
{
    //==============================================================================================
    // Function Name: tag
    //   Description: Mark the state as a needed width.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Need>()
    }

    //==============================================================================================
    // Function Name: state
    //   Description: Start without a needed width.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn state(&self) -> tree::State {
        tree::State::new(Need::default())
    }

    //==============================================================================================
    // Function Name: children
    //   Description: Define the state tree of the content.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    //==============================================================================================
    // Function Name: diff
    //   Description: Update the state tree of the content.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    //==============================================================================================
    // Function Name: size
    //   Description: Take the size of the content.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    //==============================================================================================
    // Function Name: size_hint
    //   Description: Take the size hint of the content.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    //==============================================================================================
    // Function Name: layout
    //   Description: Lay the content out and measure it on one line when the room is short.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let content = self.content.as_widget_mut();
        let child = &mut tree.children[0];
        let max = limits.max();
        if max.width <= FORM_MIN_WIDTH {
            let natural = layout::Limits::with_compression(
                Size::ZERO,
                Size::new(f32::INFINITY, max.height),
                Size::new(true, limits.compression().height),
            );
            let node = content.layout(child, renderer, &natural);
            *tree.state.downcast_mut::<Need>() = Need((self.get_need)(&node).ceil());
        }
        content.layout(child, renderer, limits)
    }

    //==============================================================================================
    // Function Name: operate
    //   Description: Tell the needed width and pass an operation on to the content.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.custom(None, layout.bounds(), tree.state.downcast_mut::<Need>());
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    //==============================================================================================
    // Function Name: update
    //   Description: Pass an event on to the content.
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
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    //==============================================================================================
    // Function Name: mouse_interaction
    //   Description: Take the pointer shape of the content.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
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
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    //==============================================================================================
    // Function Name: overlay
    //   Description: Open the dropdown lists and tooltips of the content above the page.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

// Convert the Measured Content into an Element=====================================================
impl<'a, Message, Theme, Renderer> From<Whole<'a, Message, Theme, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Renderer: renderer::Renderer + 'a,
    Message: 'a,
    Theme: 'a,
{
    //==============================================================================================
    // Function Name: from
    //   Description: Convert the measured content into a widget element.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn from(whole: Whole<'a, Message, Theme, Renderer>) -> Self {
        Element::new(whole)
    }
}
