//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Standard Library======================================================
use std::sync::LazyLock;

// Import Components from the Ab Glyph Library======================================================
use ab_glyph::{Font, FontRef, ScaleFont, point};

// Import Components from the Plotters Library======================================================
use plotters::backend::{BitMapBackend, DrawingBackend};
use plotters::style::text_anchor::{HPos, VPos};
use plotters::style::{FontFamily, FontStyle, register_font};
use plotters_backend::{
    BackendColor, BackendCoord, BackendStyle, BackendTextStyle, DrawingErrorKind,
};

// Import the Typeface from the Gudget Library======================================================
use gudget::fonts::{BOLD_BYTES, REGULAR_BYTES};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Ratio of the Plot Sizes to the Em of the Typeface=====================================
/// The font size given to a plot divided by the size at which its text is drawn.
pub const EM_RATIO: f64 = 1.24;

// Define the Scale from the Em to Ab Glyph Which Takes the Full Line Height of Inter===============
pub(crate) const SIZE_SCALE: f64 = 2478.0 / 2048.0 / EM_RATIO;

// Define the Fonts of Plotters Registered Once and Left Out If a Face Cannot Be Read===============
static FONTS: LazyLock<()> = LazyLock::new(|| {
    for (style, bytes) in [
        (FontStyle::Normal, REGULAR_BYTES),
        (FontStyle::Bold, BOLD_BYTES),
    ] {
        let _ = register_font("sans-serif", style, bytes);
    }
    LazyLock::force(&REGULAR_FACE);
    LazyLock::force(&BOLD_FACE);
});

// Define the Faces of the Typeface of the Plots Parsed before the Window Opens=====================
static REGULAR_FACE: LazyLock<Option<FontRef<'static>>> =
    LazyLock::new(|| FontRef::try_from_slice(REGULAR_BYTES).ok());
static BOLD_FACE: LazyLock<Option<FontRef<'static>>> =
    LazyLock::new(|| FontRef::try_from_slice(BOLD_BYTES).ok());

//==================================================================================================
// State
//==================================================================================================
// Declare the Bitmap Backend of the Plots==========================================================
/// Draws a plot into a buffer of pixels with the font of the interface.
pub struct PlotBackend<'a> {
    // Define the Bitmap Backend That Draws Everything but the Text=================================
    inner: BitMapBackend<'a>,
}

//==================================================================================================
// Function Name: register_plot_fonts
//   Description: Hand the embedded faces to plotters once which the first plot does by itself.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// Loads the fonts of the plots.
///
/// Call it once at the start of the program, so the first plot does not have to wait for them.
pub fn register_plot_fonts() {
    LazyLock::force(&FONTS);
}

//==================================================================================================
// Function Name: get_face
//   Description: Pick the face for a family and a style of plotters None for any other font.
//     Edit Date: Oct 11th, 2026.
//==================================================================================================
fn get_face(family: FontFamily<'_>, style: FontStyle) -> Option<&'static FontRef<'static>> {
    match (family, style) {
        (FontFamily::SansSerif, FontStyle::Normal) => REGULAR_FACE.as_ref(),
        (FontFamily::SansSerif, FontStyle::Bold) => BOLD_FACE.as_ref(),
        _ => None,
    }
}

//==================================================================================================
// Function Name: draw_glyphs
//   Description: Rasterize a text with a face giving every pixel of every glyph to the callback.
//     Edit Date: Oct 11th, 2026.
//==================================================================================================
fn draw_glyphs<E>(
    face: &FontRef<'_>,
    size: f64,
    text: &str,
    mut draw: impl FnMut(i32, i32, f32) -> Result<(), E>,
) -> Result<(), E> {
    let font = face.as_scaled(size as f32);
    let mut x_shift = 0f32;
    let mut prev = None;
    let mut pixels = Vec::new();
    for c in text.chars() {
        if let Some(previous) = prev {
            x_shift += font.kern(font.glyph_id(previous), font.glyph_id(c));
        }
        prev = Some(c);

        // Draw the Glyph at the Fractional Pen Position============================================
        let mut glyph = font.scaled_glyph(c);
        glyph.position = point(x_shift, 0.0);
        if let Some(outline) = font.outline_glyph(glyph) {
            let bounds = outline.px_bounds();
            let y_origin = ((size as f32) / 2.0 + bounds.min.y) as i32;
            let x_origin = bounds.min.x as i32;
            pixels.clear();
            outline.draw(|x, y, coverage| pixels.push((x, y, coverage)));
            for &(x, y, coverage) in &pixels {
                draw(x as i32 + x_origin, y as i32 + y_origin, coverage)?;
            }
        }
        x_shift += font.h_advance(font.glyph_id(c));
    }

    Ok(())
}

//==================================================================================================
// Implementation
//==================================================================================================
impl<'a> PlotBackend<'a> {
    //==============================================================================================
    // Function Name: with_buffer
    //   Description: Create the backend on a buffer of RGB pixels of the given size in pixels.
    //     Edit Date: Oct 11th, 2026.
    //==============================================================================================
    /// A backend for a buffer with three bytes per pixel and a size of width and height.
    pub fn with_buffer(buffer: &'a mut [u8], size: (u32, u32)) -> Self {
        register_plot_fonts();
        Self {
            inner: BitMapBackend::with_buffer(buffer, size),
        }
    }
}

impl<'a> DrawingBackend for PlotBackend<'a> {
    type ErrorType = <BitMapBackend<'a> as DrawingBackend>::ErrorType;

    //==============================================================================================
    // Function Name: get_size
    //   Description: Give the size of the buffer in pixels.
    //     Edit Date: Oct 11th, 2026.
    //==============================================================================================
    fn get_size(&self) -> (u32, u32) {
        self.inner.get_size()
    }

    //==============================================================================================
    // Function Name: ensure_prepared
    //   Description: Prepare the bitmap backend for drawing.
    //     Edit Date: Oct 11th, 2026.
    //==============================================================================================
    fn ensure_prepared(&mut self) -> Result<(), DrawingErrorKind<Self::ErrorType>> {
        self.inner.ensure_prepared()
    }

    //==============================================================================================
    // Function Name: present
    //   Description: Present the bitmap backend which has nothing to do for a buffer.
    //     Edit Date: Oct 11th, 2026.
    //==============================================================================================
    fn present(&mut self) -> Result<(), DrawingErrorKind<Self::ErrorType>> {
        self.inner.present()
    }

    //==============================================================================================
    // Function Name: draw_pixel
    //   Description: Blend one pixel into the buffer.
    //     Edit Date: Oct 11th, 2026.
    //==============================================================================================
    fn draw_pixel(
        &mut self,
        point: BackendCoord,
        color: BackendColor,
    ) -> Result<(), DrawingErrorKind<Self::ErrorType>> {
        self.inner.draw_pixel(point, color)
    }

    //==============================================================================================
    // Function Name: draw_line
    //   Description: Draw a line with the line routine of the bitmap backend.
    //     Edit Date: Oct 11th, 2026.
    //==============================================================================================
    fn draw_line<S: BackendStyle>(
        &mut self,
        from: BackendCoord,
        to: BackendCoord,
        style: &S,
    ) -> Result<(), DrawingErrorKind<Self::ErrorType>> {
        self.inner.draw_line(from, to, style)
    }

    //==============================================================================================
    // Function Name: draw_rect
    //   Description: Draw a rectangle with the rectangle routine of the bitmap backend.
    //     Edit Date: Oct 11th, 2026.
    //==============================================================================================
    fn draw_rect<S: BackendStyle>(
        &mut self,
        upper_left: BackendCoord,
        bottom_right: BackendCoord,
        style: &S,
        fill: bool,
    ) -> Result<(), DrawingErrorKind<Self::ErrorType>> {
        self.inner.draw_rect(upper_left, bottom_right, style, fill)
    }

    //==============================================================================================
    // Function Name: blit_bitmap
    //   Description: Copy a bitmap into the buffer with the routine of the bitmap backend.
    //     Edit Date: Oct 11th, 2026.
    //==============================================================================================
    fn blit_bitmap(
        &mut self,
        pos: BackendCoord,
        size: (u32, u32),
        src: &[u8],
    ) -> Result<(), DrawingErrorKind<Self::ErrorType>> {
        self.inner.blit_bitmap(pos, size, src)
    }

    //==============================================================================================
    // Function Name: draw_text
    //   Description: Draw a text as the default does with the application typeface.
    //     Edit Date: Oct 11th, 2026.
    //==============================================================================================
    fn draw_text<TStyle: BackendTextStyle>(
        &mut self,
        text: &str,
        style: &TStyle,
        pos: BackendCoord,
    ) -> Result<(), DrawingErrorKind<Self::ErrorType>> {
        let color = style.color();
        if color.alpha == 0.0 {
            return Ok(());
        }

        // Place the Text by Its Anchor and Its Layout Box==========================================
        let ((min_x, min_y), (max_x, max_y)) = style
            .layout_box(text)
            .map_err(|error| DrawingErrorKind::FontError(Box::new(error)))?;
        let (width, height) = (max_x - min_x, max_y - min_y);
        let dx = match style.anchor().h_pos {
            HPos::Left => 0,
            HPos::Right => -width,
            HPos::Center => -width / 2,
        };
        let dy = match style.anchor().v_pos {
            VPos::Top => 0,
            VPos::Center => -height / 2,
            VPos::Bottom => -height,
        };

        // Turn the Text and Clip It to the Buffer==================================================
        let transform = style.transform();
        let (buffer_width, buffer_height) = self.inner.get_size();
        let mut put_pixel = |x: i32, y: i32, color: BackendColor| {
            let (x, y) = transform.transform(x + dx - min_x, y + dy - min_y);
            let (x, y) = (pos.0 + x, pos.1 + y);
            if x >= 0 && x < buffer_width as i32 && y >= 0 && y < buffer_height as i32 {
                self.inner.draw_pixel((x, y), color)
            } else {
                Ok(())
            }
        };

        // Rasterize the Typeface of the Application and Leave Any Other Font to Plotters===========
        match get_face(style.family(), style.style()) {
            Some(face) => draw_glyphs(face, style.size(), text, |x, y, coverage| {
                put_pixel(
                    x,
                    y,
                    BackendColor {
                        alpha: color.alpha * f64::from(coverage),
                        rgb: color.rgb,
                    },
                )
            }),
            None => style
                .draw(text, (0, 0), put_pixel)
                .map_err(|error| DrawingErrorKind::FontError(Box::new(error)))?,
        }
    }
}
