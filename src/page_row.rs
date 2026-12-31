//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree};
use iced::advanced::{Clipboard, Shell, Widget, overlay};
use iced::{Element, Event, Length, Rectangle, Size, Vector, mouse};

// Import the Shared Sizes==========================================================================
use crate::sizes::{FORM_MIN_WIDTH, PAGE_MIN_GAP, PAGE_PADDING, PAGE_PORTION, SIDEBAR_PORTION};

// Import the Search for the Room a Form Can Give Up================================================
use crate::whole::{get_spare_width, measure};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Width Portions of the Form and of Each of the Three Gaps around Cards on a Page=======
const FORM_WIDTH_PORTION: u16 = 14;
const PAGE_GAP_PORTION: u16 = 1;

// Define the Plot Width for Which a Form Gives Up Its Empty Margins================================
const PLOT_WISHED_WIDTH: f32 = 420.0;

// Define the Width a Form Keeps However Little Its Rows Need=======================================
const FORM_LEAST_WIDTH: f32 = 440.0;

//==================================================================================================
// Options
//==================================================================================================
// Declare How the Two Parts Share the Width of the Page============================================
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Split {
    // Define a Form beside a Plot with Equal Gaps==================================================
    Form,

    // Define a Sidebar beside a Page without Gaps==================================================
    SideBar,

    // Define Two Controls in One Row with a Gap between Them=======================================
    Controls(f32),
}

//==================================================================================================
// State
//==================================================================================================
// Declare the Structure PageRow====================================================================
pub struct PageRow<'a, Message, Theme, Renderer> {
    // Define the Part on the Left and the Part on the Right========================================
    children: [Element<'a, Message, Theme, Renderer>; 2],

    // Define How the Two Parts Share the Width=====================================================
    split: Split,
}

//==================================================================================================
// Implementation
//==================================================================================================
impl<'a, Message, Theme, Renderer> PageRow<'a, Message, Theme, Renderer> {
    //==============================================================================================
    // New Structure
    //==============================================================================================
    pub fn new(
        split: Split,
        left: impl Into<Element<'a, Message, Theme, Renderer>>,
        right: impl Into<Element<'a, Message, Theme, Renderer>>,
    ) -> Self {
        Self {
            children: [left.into(), right.into()],
            split,
        }
    }
}

impl<Message, Theme, Renderer> PageRow<'_, Message, Theme, Renderer>
where
    Renderer: renderer::Renderer,
{
    //==============================================================================================
    // Function Name: place_form
    //   Description: Give the plot what the narrowest form leaves and share the rest with the gaps.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn place_form(&mut self, tree: &mut Tree, renderer: &Renderer, max: Size) -> Vec<layout::Node> {
        let height = (max.height - 2.0 * PAGE_PADDING).max(0.0);
        let least_form = self.get_least_form_width(tree, renderer, Size::new(max.width, height));
        let [form, plot] = &mut self.children;

        // Lay the Plot Out First Leaving Room for the Narrowest Form and Gaps======================
        let plot_width = (max.width - least_form - 3.0 * PAGE_MIN_GAP).max(0.0);
        let plot_limits = layout::Limits::new(Size::ZERO, Size::new(plot_width, height));
        let plot_node = plot
            .as_widget_mut()
            .layout(&mut tree.children[1], renderer, &plot_limits);

        // Narrow the Gaps before the Form Falls below Its Narrowest Width==========================
        let rest = (max.width - plot_node.size().width).max(0.0);
        let share = rest * f32::from(FORM_WIDTH_PORTION)
            / f32::from(FORM_WIDTH_PORTION + 3 * PAGE_GAP_PORTION);
        let narrowest = least_form.min(rest - 3.0 * PAGE_MIN_GAP).max(0.0);
        let form_width = share.max(narrowest);
        let gap = (rest - form_width) / 3.0;
        let form_limits = layout::Limits::new(Size::ZERO, Size::new(form_width, height));
        let form_node = form
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, &form_limits);

        // Center the Form and the Plot in the Height of the Page===================================
        let top = |part: &layout::Node| PAGE_PADDING + (height - part.size().height) / 2.0;
        let form_top = top(&form_node);
        let plot_top = top(&plot_node);
        vec![
            form_node.move_to((gap, form_top)),
            plot_node.move_to((2.0 * gap + form_width, plot_top)),
        ]
    }

    //==============================================================================================
    // Function Name: get_least_form_width
    //   Description: Let the form give up its empty margins for a plot that gets too small.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn get_least_form_width(&mut self, tree: &mut Tree, renderer: &Renderer, room: Size) -> f32 {
        // Keep the Form As It Is While the Plot Has Enough Room====================================
        let rest = room.width - 3.0 * PAGE_MIN_GAP - PLOT_WISHED_WIDTH.min(room.height);
        if rest >= FORM_MIN_WIDTH {
            return FORM_MIN_WIDTH;
        }

        // Measure How Much the Form Can Lose before a Control in It Is Squeezed====================
        let [form, _] = &mut self.children;
        let tree = &mut tree.children[0];
        let limits = layout::Limits::new(Size::ZERO, Size::new(FORM_MIN_WIDTH, room.height));
        let node = measure(|| form.as_widget_mut().layout(tree, renderer, &limits));
        let spare = get_spare_width(form, tree, &node, renderer);
        let needed = (FORM_MIN_WIDTH - spare).clamp(FORM_LEAST_WIDTH, FORM_MIN_WIDTH);
        rest.clamp(needed, FORM_MIN_WIDTH)
    }

    //==============================================================================================
    // Function Name: place_side_bar
    //   Description: Give the sidebar its share of the width but never less than its labels need.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn place_side_bar(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        max: Size,
    ) -> Vec<layout::Node> {
        // Measure the Longest Label on One Line====================================================
        let [side_bar, page] = &mut self.children;
        let natural = layout::Limits::with_compression(
            Size::ZERO,
            Size::new(f32::INFINITY, max.height),
            Size::new(true, false),
        );
        let needed = side_bar
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, &natural)
            .size()
            .width
            .ceil();

        // Lay the Page Out in the Width the Sidebar Leaves=========================================
        let share =
            max.width * f32::from(SIDEBAR_PORTION) / f32::from(SIDEBAR_PORTION + PAGE_PORTION);
        let width = share.max(needed).min(max.width);
        let get_limits = |width: f32| layout::Limits::new(Size::ZERO, Size::new(width, max.height));
        let side_node =
            side_bar
                .as_widget_mut()
                .layout(&mut tree.children[0], renderer, &get_limits(width));
        let page_node = page.as_widget_mut().layout(
            &mut tree.children[1],
            renderer,
            &get_limits(max.width - width),
        );
        vec![side_node, page_node.move_to((width, 0.0))]
    }

    //==============================================================================================
    // Function Name: place_controls
    //   Description: Give the last control its whole width and the first one what is left.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn place_controls(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
        gap: f32,
    ) -> layout::Node {
        let max = limits.max();
        let mut rest = (max.width - gap).max(0.0);
        let mut nodes = [layout::Node::default(), layout::Node::default()];

        // Lay a Control Which Fills the Rest Out Last==============================================
        let is_filling = |control: &Element<'_, Message, Theme, Renderer>| {
            !limits.compression().width && control.as_widget().size().width.is_fill()
        };
        let order = if is_filling(&self.children[1]) {
            [0, 1]
        } else {
            [1, 0]
        };
        for place in order {
            let is_filling = is_filling(&self.children[place]);
            let limits = layout::Limits::with_compression(
                Size::ZERO,
                Size::new(rest, max.height),
                Size::new(!is_filling, false),
            );
            let control = self.children[place].as_widget_mut();
            nodes[place] = control.layout(&mut tree.children[place], renderer, &limits);
            rest = (rest - nodes[place].size().width).max(0.0);
        }

        // Center Both Controls in the Height of the Row============================================
        let start = nodes[0].size().width + gap;
        let width = start + nodes[1].size().width;
        let [first, last] = nodes.map(|node| {
            let top = (max.height - node.size().height) / 2.0;
            node.move_to((0.0, top))
        });
        let last = last.translate(Vector::new(start, 0.0));
        layout::Node::with_children(Size::new(width, max.height), vec![first, last])
    }
}

//==================================================================================================
// Widget Logic
//==================================================================================================
impl<Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for PageRow<'_, Message, Theme, Renderer>
where
    Renderer: renderer::Renderer,
{
    //==============================================================================================
    // Function Name: children
    //   Description: Define the state trees of the two parts.
    //     Edit Date: Dec 29th, 2026.
    //==============================================================================================
    fn children(&self) -> Vec<Tree> {
        self.children.iter().map(Tree::new).collect()
    }

    //==============================================================================================
    // Function Name: diff
    //   Description: Update the state trees of the two parts.
    //     Edit Date: Dec 29th, 2026.
    //==============================================================================================
    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.children);
    }

    //==============================================================================================
    // Function Name: size
    //   Description: Take the whole page or for two controls only their own width.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn size(&self) -> Size<Length> {
        match self.split {
            Split::Form | Split::SideBar => Size::new(Length::Fill, Length::Fill),
            Split::Controls(_) => {
                let [first, last] = &self.children;
                let width = first.as_widget().size().width;
                let width = width.enclose(last.as_widget().size().width);
                Size::new(Length::Shrink.enclose(width), Length::Fill)
            }
        }
    }

    //==============================================================================================
    // Function Name: layout
    //   Description: Place the two parts side by side in the whole page.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let max = limits.max();
        let parts = match self.split {
            Split::Form => self.place_form(tree, renderer, max),
            Split::SideBar => self.place_side_bar(tree, renderer, max),
            Split::Controls(gap) => return self.place_controls(tree, renderer, limits, gap),
        };
        layout::Node::with_children(max, parts)
    }

    //==============================================================================================
    // Function Name: operate
    //   Description: Pass an operation to the two parts.
    //     Edit Date: Dec 29th, 2026.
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
    //   Description: Pass an event to the two parts.
    //     Edit Date: Dec 29th, 2026.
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
    //     Edit Date: Dec 29th, 2026.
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
    //   Description: Draw the form and the plot.
    //     Edit Date: Dec 29th, 2026.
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
    //   Description: Open the dropdown lists and tooltips of the two parts above the page.
    //     Edit Date: Dec 29th, 2026.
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

// Convert the Page Row into an Element=============================================================
impl<'a, Message, Theme, Renderer> From<PageRow<'a, Message, Theme, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Renderer: renderer::Renderer + 'a,
    Message: 'a,
    Theme: 'a,
{
    //==============================================================================================
    // Function Name: from
    //   Description: Convert the page row into a widget element.
    //     Edit Date: Dec 29th, 2026.
    //==============================================================================================
    fn from(page_row: PageRow<'a, Message, Theme, Renderer>) -> Self {
        Element::new(page_row)
    }
}
