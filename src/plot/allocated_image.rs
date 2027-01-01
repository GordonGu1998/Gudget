//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::advanced::Widget;
use iced::advanced::image::{self, Allocation};
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Tree, tree};
use iced::widget::image::{Handle, Image};
use iced::{Element, Length, Rectangle, Size, mouse};

//==================================================================================================
// State
//==================================================================================================
// Declare the Structure AllocatedImage=============================================================
/// Shows an image that is ready before it is drawn, so a new plot appears without a flicker.
pub struct AllocatedImage {
    // Define the Handle to Allocate before Drawing=================================================
    handle: Handle,

    // Define the Image Widget Performing the Layout and Drawing====================================
    image: Image,

    // Define Whether the Image Takes the Largest Square the Available Space Allows=================
    square: bool,
}

// Declare the Structure AllocationState============================================================
#[derive(Default)]
struct AllocationState {
    // Define the Allocation Keeping the Handle Resident in the Renderer============================
    allocation: Option<Allocation>,
}

//==================================================================================================
// Implementation
//==================================================================================================
impl AllocatedImage {
    //==============================================================================================
    // Helper Functions
    //==============================================================================================
    //==============================================================================================
    // Function Name: width
    //   Description: Set the width of the image.
    //     Edit Date: Oct 11th, 2026.
    //==============================================================================================
    /// Sets the width of the image.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.image = self.image.width(width);
        self
    }

    //==============================================================================================
    // Function Name: height
    //   Description: Set the height of the image.
    //     Edit Date: Oct 11th, 2026.
    //==============================================================================================
    /// Sets the height of the image.
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.image = self.image.height(height);
        self
    }

    //==============================================================================================
    // Function Name: square
    //   Description: Make the image take the largest square so a shrinking parent hugs it.
    //     Edit Date: Oct 11th, 2026.
    //==============================================================================================
    /// Makes the image take the largest square that fits.
    pub fn square(mut self) -> Self {
        self.square = true;
        self
    }

    //==============================================================================================
    // New Structure
    //==============================================================================================
    /// A widget for a picture, such as the handle of a plot.
    pub fn new(handle: Handle) -> Self {
        // Define the Handle and the Image Widget===================================================
        Self {
            image: Image::new(handle.clone()),
            handle,
            square: false,
        }
    }
}

//==================================================================================================
// Widget Logic
//==================================================================================================
impl<Message, Theme, Renderer> Widget<Message, Theme, Renderer> for AllocatedImage
where
    Renderer: image::Renderer<Handle = Handle>,
{
    //==============================================================================================
    // Function Name: tag
    //   Description: Define the tag identifying the allocation state.
    //     Edit Date: Oct 11th, 2026.
    //==============================================================================================
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<AllocationState>()
    }

    //==============================================================================================
    // Function Name: state
    //   Description: Define the initial allocation state.
    //     Edit Date: Oct 11th, 2026.
    //==============================================================================================
    fn state(&self) -> tree::State {
        tree::State::new(AllocationState::default())
    }

    //==============================================================================================
    // Function Name: size
    //   Description: Define the size of the image.
    //     Edit Date: Oct 11th, 2026.
    //==============================================================================================
    fn size(&self) -> Size<Length> {
        // Shrink around the Square When Its Side Comes from the Available Space====================
        if self.square {
            return Size::new(Length::Shrink, Length::Shrink);
        }
        <Image as Widget<Message, Theme, Renderer>>::size(&self.image)
    }

    //==============================================================================================
    // Function Name: layout
    //   Description: Define the layout of the image.
    //     Edit Date: Oct 11th, 2026.
    //==============================================================================================
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        // Allocate the Handle Synchronously When It Differs from the Held Allocation===============
        let state = tree.state.downcast_mut::<AllocationState>();
        let is_allocated = state
            .allocation
            .as_ref()
            .is_some_and(|allocation| allocation.handle().id() == self.handle.id());

        if !is_allocated {
            state.allocation = renderer.load_image(&self.handle).ok();
        }

        // Lay Out the Largest Square of the Available Space When the Space Is Bounded==============
        if self.square {
            let side = limits.max().width.min(limits.max().height);
            if side.is_finite() {
                return layout::Node::new(Size::new(side, side));
            }
        }

        // Lay Out the Image Now That Its Dimensions Are Known======================================
        <Image as Widget<Message, Theme, Renderer>>::layout(&mut self.image, tree, renderer, limits)
    }

    //==============================================================================================
    // Function Name: draw
    //   Description: Define the drawing of the image.
    //     Edit Date: Oct 11th, 2026.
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
        <Image as Widget<Message, Theme, Renderer>>::draw(
            &self.image,
            tree,
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }
}

// Convert the Allocated Image into an Element======================================================
impl<'a, Message, Theme, Renderer> From<AllocatedImage> for Element<'a, Message, Theme, Renderer>
where
    Renderer: image::Renderer<Handle = Handle> + 'a,
    Message: 'a,
    Theme: 'a,
{
    //==============================================================================================
    // Function Name: from
    //   Description: Convert the allocated image into a widget element.
    //     Edit Date: Oct 11th, 2026.
    //==============================================================================================
    fn from(allocated_image: AllocatedImage) -> Self {
        Element::new(allocated_image)
    }
}
