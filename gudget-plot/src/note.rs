//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::widget::image::Handle;

// Import Components from the Rayon Library=========================================================
use rayon::prelude::*;

// Import Components from the Plotters Library======================================================
use plotters::drawing::IntoDrawingArea;
use plotters::prelude::{Circle, FontStyle, RGBColor, Rectangle};
use plotters::style::Color;
use plotters::style::text_anchor::{HPos, Pos, VPos};

// Import the Bitmap Backend That Draws the Text with the Corrected Glyph Placement=================
use crate::backend::PlotBackend;

// Import the Shared Types Constants and Helpers from the Chart Module==============================
use crate::chart::{CHART_MARGIN, PlotError, PlotResult, get_plot_font, get_rgba_handle};

// Import the Themes from the Gudget Library========================================================
use gudget::theme::ThemeOption;

//==================================================================================================
// Constants
//==================================================================================================
// Define the Size of the Text of the Chip in the Units of the Labels of the Axes===================
const CHIP_TEXT_SIZE: f64 = 25.0;

// Define the Space between the Text and the Edge of the Chip in Pixels=============================
const CHIP_PADDING_X: i32 = 22;
const CHIP_PADDING_Y: i32 = 11;

// Define the Space between Two Chips in Pixels=====================================================
const CHIP_GAP: i32 = 12;

//==================================================================================================
// Function Name: try_get_noted_handle
//   Description: Stamp note chips above each other at the bottom left of a finished picture.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn try_get_noted_handle(handle: &Handle, notes: &[&str]) -> PlotResult<Handle> {
    let Handle::Rgba {
        width,
        height,
        pixels,
        ..
    } = handle
    else {
        return Err(PlotError);
    };
    let (img_width, img_height) = (*width, *height);
    if pixels.len() != img_width as usize * img_height as usize * 4 {
        return Err(PlotError);
    }

    // Take the Colors of the Chip from the Light Theme as the Chips on the Screen Do===============
    let light = ThemeOption::Light.resolve(iced::theme::Mode::None);
    let palette = light.extended_palette().secondary.base;
    let to_rgb = |color: iced::Color| {
        let [red, green, blue, _] = color.into_rgba8();
        RGBColor(red, green, blue)
    };
    let (fill, ink) = (to_rgb(palette.color), to_rgb(palette.text));

    // Read the Picture into an RGB Buffer to Draw on It============================================
    let mut rgb_buffer: Vec<u8> = pixels
        .par_chunks_exact(4)
        .flat_map_iter(|rgba| [rgba[0], rgba[1], rgba[2]])
        .collect();
    {
        let root =
            PlotBackend::with_buffer(&mut rgb_buffer, (img_width, img_height)).into_drawing_area();

        let mut bottom = img_height as i32 - (CHART_MARGIN / 2) as i32;
        for note in notes.iter().rev() {
            // Measure the Text and Size the Pill around It=========================================
            let font = get_plot_font(CHIP_TEXT_SIZE, FontStyle::Normal)
                .color(&ink)
                .pos(Pos::new(HPos::Left, VPos::Center));
            let (text_width, text_height) =
                root.estimate_text_size(note, &font).unwrap_or((300, 30));
            let chip_height = text_height as i32 + 2 * CHIP_PADDING_Y;
            let chip_width = text_width as i32 + 2 * CHIP_PADDING_X;
            let radius = chip_height / 2;

            // Put the Pill at the Bottom Left with Half the Margin of the Charts around It=========
            let left = (CHART_MARGIN / 2) as i32;
            let top = bottom - chip_height;
            let middle = top + radius;

            // Draw the Body of the Pill and Its Two Round Ends=====================================
            root.draw(&Rectangle::new(
                [(left + radius, top), (left + chip_width - radius, bottom)],
                fill.filled(),
            ))?;
            for x in [left + radius, left + chip_width - radius] {
                root.draw(&Circle::new((x, middle), radius, fill.filled()))?;
            }

            // Draw the Note inside the Pill========================================================
            root.draw_text(note, &font, (left + CHIP_PADDING_X, middle))?;
            bottom = top - CHIP_GAP;
        }
        root.present()?;
    }

    Ok(get_rgba_handle(&rgb_buffer, (img_width, img_height)))
}

//==================================================================================================
// Function Name: get_noted_handle
//   Description: Get the picture with its notes at the bottom left or the picture as it was.
//     Edit Date: Nov 21st, 2026.
//==================================================================================================
/// Writes short notes on a finished plot, in its lower left corner.
pub fn get_noted_handle(handle: &Handle, notes: &[&str]) -> Handle {
    if notes.is_empty() {
        return handle.clone();
    }
    try_get_noted_handle(handle, notes).unwrap_or_else(|_| handle.clone())
}
