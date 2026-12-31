//==================================================================================================
// Import
//==================================================================================================
// Import Constants and the Shared Cell from the Standard Library===================================
use std::cell::RefCell;
use std::f32::consts::FRAC_PI_2;

// Import Components from the Iced Library==========================================================
use iced::mouse::Cursor;
use iced::widget::canvas::{self, Cache, Frame, Geometry, Path, Stroke, Text};
use iced::{
    Color, Element, Length, Pixels, Point, Radians, Rectangle, Renderer, Size, Theme, Vector,
    alignment,
};

// Import the Fonts from the Gudget Library=========================================================
use gudget::fonts;

// Import the Ratio of the Plot Sizes to the Em of the Typeface=====================================
use crate::backend::EM_RATIO;

// Import the Scale of the Colors of the Heatmaps===================================================
use crate::label::ColorScale;

// Import the Color Map from the Types==============================================================
use crate::colormap::ColorMap;

//==================================================================================================
// Constants
//==================================================================================================
// Define the Sizes of the Colorbar in the Pixels of a Plot as the Heatmaps Draw Them===============
const BAR_WIDTH: f32 = 40.0;
const BAR_MARGIN: f32 = 4.0;
const TICK_LENGTH: f32 = 6.0;
const LABEL_GAP: f32 = 12.0;
const LABEL_SIZE: f32 = 25.0;
const CAPTION_SIZE: f32 = 35.0;
const CAPTION_MARGIN: f32 = 20.0;
const LINE_WIDTH: f32 = 1.5;

// Define the Width of the Whole Colorbar Which Holds the Bar the Labels and the Caption============
const BLOCK_WIDTH: f32 = 216.0;

// Define the Steps of the Gradient as in the Heatmaps==============================================
const GRADIENT_STEPS: usize = 200;

//==================================================================================================
// State
//==================================================================================================
// Declare the Colorbar Drawn over a 3D View with the Range of the Colors and the Color Map=========
/// A colorbar drawn over the right edge of a 3D view, in the look of the heatmaps.
pub struct Colorbar {
    // Define the Range of the Field in the Unit Shown with the Labeled Values======================
    values: ColorScale,

    // Define the Color Map=========================================================================
    color_map: ColorMap,

    // Define the Caption Written along the Bar with the Unit=======================================
    caption: String,

    // Define the Scale Factor of the Window Which Turns the Pixels of a Plot into Logical Ones=====
    scale: f32,
}

// Declare What the Colorbar Was Drawn With to Draw It Again Only When It Differs===================
#[derive(Debug, Clone, PartialEq)]
struct DrawKey {
    // Define the Values of the Scale===============================================================
    values: ColorScale,

    // Define the Colors of the Scale===============================================================
    color_map: ColorMap,

    // Define the Caption beside the Scale==========================================================
    caption: String,

    // Define the Pixels of the Screen per Point====================================================
    scale: f32,

    // Define the Color of the Texts================================================================
    text_color: Color,
}

// Declare the Drawn Colorbar Kept by the Canvas from One Frame to the Next=========================
/// The drawn colorbar, kept until its values or colors change.
#[derive(Default)]
pub struct DrawnColorbar {
    // Define the Drawing Kept between Frames=======================================================
    cache: Cache,

    // Define the Values Drawn Last=================================================================
    key: RefCell<Option<DrawKey>>,
}

//==================================================================================================
// Implementation
//==================================================================================================
impl Colorbar {
    //==============================================================================================
    // Function Name: new
    //   Description: Prepare the colorbar of a field with the labels of the heatmaps.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    /// A colorbar for a range of values.
    ///
    /// `noise` is the largest difference that is only numerical noise. `scale` is the scale factor
    /// of the window.
    pub fn new(
        range: (f64, f64),
        noise: f64,
        color_map: ColorMap,
        caption: &str,
        scale: f32,
    ) -> Self {
        // Take the Range from Zero to One When the Values Give None================================
        let is_valid = (range.1 - range.0).is_finite() && range.0 <= range.1;
        let (low, high) = if is_valid { range } else { (0.0, 1.0) };
        Self {
            values: ColorScale::new(low, high, noise),
            color_map,
            caption: caption.to_string(),
            scale: scale.max(0.5),
        }
    }

    //==============================================================================================
    // Function Name: view
    //   Description: Build the canvas of the colorbar for the right edge of a 3D view.
    //     Edit Date: Oct 12th, 2026.
    //==============================================================================================
    /// The colorbar as an element, as tall as the space it gets.
    pub fn view<'a, Message: 'a>(self) -> Element<'a, Message> {
        let width = BLOCK_WIDTH / self.scale;
        iced::widget::canvas(self)
            .width(Length::Fixed(width))
            .height(Length::Fill)
            .into()
    }

    //==============================================================================================
    // Function Name: draw_bar
    //   Description: Draw the gradient with its axis line ticks labels and caption as heatmaps do.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn draw_bar(&self, frame: &mut Frame, text_color: Color, bounds: Rectangle) {
        let (low, high) = (self.values.low, self.values.high);

        // Turn the Pixels of a Plot into Logical Pixels and Its Font Pixels into Text Sizes========
        let unit = 1.0 / self.scale;
        let em = unit / EM_RATIO as f32;
        let (bar_width, left) = (BAR_WIDTH * unit, BAR_MARGIN * unit);
        let margin = LABEL_SIZE * em;
        let (top, bottom) = (margin, bounds.height - margin);
        let height = (bottom - top).max(1.0);
        let line = Stroke::default()
            .with_color(text_color)
            .with_width(LINE_WIDTH * unit);

        // Draw the Gradient from the Smallest Value at the Bottom to the Largest at the Top========
        let step = height / GRADIENT_STEPS as f32;
        for index in 0..GRADIENT_STEPS {
            let norm = (index as f64 + 0.5) / GRADIENT_STEPS as f64;
            let [red, green, blue] = self.color_map.get_rgb(norm);
            frame.fill_rectangle(
                Point::new(left, bottom - (index + 1) as f32 * step),
                Size::new(bar_width, step + 0.5),
                Color::from_rgb8(red, green, blue),
            );
        }

        // Draw the Axis Line on the Right Edge of the Bar as the Heatmaps Do=======================
        let right = left + bar_width;
        frame.stroke(
            &Path::line(Point::new(right, top), Point::new(right, bottom)),
            line,
        );

        // Draw the Tick and the Label of Every Labeled Value=======================================
        for &tick in &self.values.ticks {
            let share = ((tick - low) / (high - low)).clamp(0.0, 1.0) as f32;
            let y = bottom - share * height;
            frame.stroke(
                &Path::line(
                    Point::new(right, y),
                    Point::new(right + TICK_LENGTH * unit, y),
                ),
                line,
            );
            frame.fill_text(Text {
                content: self.values.get_text(tick),
                position: Point::new(right + (TICK_LENGTH + LABEL_GAP) * unit, y),
                color: text_color,
                size: Pixels(LABEL_SIZE * em),
                font: fonts::REGULAR,
                align_x: iced::advanced::text::Alignment::Left,
                align_y: alignment::Vertical::Center,
                ..Text::default()
            });
        }

        // Write the Caption along the Bar Reading from the Top to the Bottom as the Heatmaps Do====
        frame.with_save(|frame| {
            frame.translate(Vector::new(
                bounds.width - CAPTION_MARGIN * unit,
                top + 0.5 * height,
            ));
            frame.rotate(Radians(FRAC_PI_2));
            frame.fill_text(Text {
                content: self.caption.clone(),
                position: Point::ORIGIN,
                color: text_color,
                size: Pixels(CAPTION_SIZE * em),
                font: fonts::REGULAR,
                align_x: iced::advanced::text::Alignment::Center,
                align_y: alignment::Vertical::Center,
                ..Text::default()
            });
        });
    }
}

//==================================================================================================
// Function Name: get_center_shift
//   Description: Get the shift of the view center that centers a model beside the colorbar.
//     Edit Date: Oct 12th, 2026.
//==================================================================================================
/// How far to move a model to the side, so it stays centered beside the colorbar.
///
/// Pass the result to `ModelView::set_view_shift`. `resolution` is the side of the view in pixels,
/// `scale` the scale factor of the window and `gap` the space beside the colorbar.
pub fn get_center_shift(resolution: u32, scale: f32, gap: f32) -> f64 {
    -f64::from(BLOCK_WIDTH + gap * scale.max(0.5)) / f64::from(resolution.max(1))
}

//==================================================================================================
// Widget Logic
//==================================================================================================
impl<Message> canvas::Program<Message> for Colorbar {
    type State = DrawnColorbar;

    //==============================================================================================
    // Function Name: draw
    //   Description: Draw the colorbar again only when its values its colors or its caption change.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn draw(
        &self,
        drawn: &DrawnColorbar,
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _cursor: Cursor,
    ) -> Vec<Geometry> {
        let text_color = theme.palette().text;
        let is_same = drawn.key.borrow().as_ref().is_some_and(|key| {
            (key.color_map, key.scale, key.text_color) == (self.color_map, self.scale, text_color)
                && key.values == self.values
                && key.caption == self.caption
        });
        if !is_same {
            drawn.cache.clear();
            *drawn.key.borrow_mut() = Some(DrawKey {
                values: self.values.clone(),
                color_map: self.color_map,
                caption: self.caption.clone(),
                scale: self.scale,
                text_color,
            });
        }
        vec![drawn.cache.draw(renderer, bounds.size(), |frame| {
            self.draw_bar(frame, text_color, bounds);
        })]
    }
}
