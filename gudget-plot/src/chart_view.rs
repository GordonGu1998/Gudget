//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::advanced::layout::{self, Layout};
use iced::advanced::text::{self, Paragraph};
use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget, image, renderer};
use iced::widget::image::Handle;
use iced::{
    Color, Element, Event, Font, Length, Pixels, Point, Rectangle, Shadow, Size, Theme, alignment,
    border, mouse,
};

// Import the Typeface and the Look of What Opens over a Page=======================================
use gudget::fonts::{BOLD, REGULAR};
use gudget::style::get_menu_style;

// Import the Image and the Values of a Drawn Plot==================================================
use crate::allocated_image::AllocatedImage;
use crate::reading::{Chart, Reading, ReadingRow};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Text Size and the Height of a Row of the Box==========================================
const TEXT_SIZE: f32 = 13.0;
const ROW_HEIGHT: f32 = 21.0;

// Define the Width in Which No Line Is Cut=========================================================
const MAX_TEXT_WIDTH: f32 = 4096.0;

// Define the Space Inside the Box and between a Name and Its Value=================================
const BOX_PADDING: [f32; 2] = [12.0, 7.0];
const VALUE_GAP: f32 = 18.0;

// Define the Gap between the Mouse and the Box and the Gap between the Box and the Edges===========
const MOUSE_GAP: f32 = 14.0;
const EDGE_GAP: f32 = 6.0;

// Define the Width of the Column with the Colors and the Sizes of a Stroke and of a Cell===========
const KEY_WIDTH: f32 = 22.0;
const STROKE_SIZE: Size = Size::new(14.0, 3.0);
const CELL_SIZE: Size = Size::new(12.0, 12.0);

// Define the Size of the Dot on a Line and the Width of Its Edge===================================
const DOT_SIZE: f32 = 11.0;
const DOT_BORDER_WIDTH: f32 = 2.0;

// Define the Opacity of the Names and of the Rule over Lines=======================================
const NAME_OPACITY: f32 = 0.72;
const RULE_OPACITY: f32 = 0.45;

// Define the White Cross over a Heatmap with Its Dark Edge Seen on Every Color=====================
const CROSS: Color = Color {
    a: 0.9,
    ..Color::WHITE
};
const CROSS_EDGE: Color = Color {
    a: 0.28,
    ..Color::BLACK
};

//==================================================================================================
// State
//==================================================================================================
// Declare the Widget That Shows a Plot and Its Values under the Mouse==============================
/// Shows a plot and the values under the mouse.
///
/// A line plot lists the value of every line, and a heatmap shows the value of the cell.
pub struct ChartView {
    // Define the Chart to Show=====================================================================
    chart: Chart,

    // Define the Picture of the Chart==============================================================
    image: AllocatedImage,
}

// Declare Whether the Values Were Shown at the Last Move of the Mouse==============================
#[derive(Default)]
struct HoverState {
    // Define Whether the Mouse Is over the Plot====================================================
    is_hovered: bool,
}

//==================================================================================================
// Implementation
//==================================================================================================
impl ChartView {
    //==============================================================================================
    // New Structure
    //==============================================================================================
    /// A widget for a drawn plot. Turn it into an `Element` with `into()`.
    pub fn new(chart: &Chart) -> Self {
        Self {
            chart: chart.clone(),
            image: AllocatedImage::new(chart.get_handle()),
        }
    }

    //==============================================================================================
    // Function Name: get_plot_bounds
    //   Description: Get the plot area on the screen.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn get_plot_bounds(&self, bounds: Rectangle) -> Option<Rectangle> {
        let [left, top, right, bottom] = self.chart.data.as_ref()?.area;
        Some(Rectangle {
            x: bounds.x + left * bounds.width,
            y: bounds.y + top * bounds.height,
            width: (right - left) * bounds.width,
            height: (bottom - top) * bounds.height,
        })
    }

    //==============================================================================================
    // Function Name: read
    //   Description: Read the values under the mouse.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn read(&self, plot: Rectangle, cursor: mouse::Cursor) -> Option<(Point, Reading)> {
        let position = cursor.position_over(plot)?;
        let across = f64::from((position.x - plot.x) / plot.width);
        let up = 1.0 - f64::from((position.y - plot.y) / plot.height);
        Some((position, self.chart.read([across, up])?))
    }
}

//==================================================================================================
// Widget Logic
//==================================================================================================
impl<Message, Renderer> Widget<Message, Theme, Renderer> for ChartView
where
    Renderer: image::Renderer<Handle = Handle> + text::Renderer<Font = Font>,
{
    //==============================================================================================
    // Function Name: tag
    //   Description: Define the tag identifying the state of the mouse.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<HoverState>()
    }

    //==============================================================================================
    // Function Name: state
    //   Description: Define the state before the mouse moves.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn state(&self) -> tree::State {
        tree::State::new(HoverState::default())
    }

    //==============================================================================================
    // Function Name: children
    //   Description: Define the state of the image below the values.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(
            &self.image as &dyn Widget<Message, Theme, Renderer>,
        )]
    }

    //==============================================================================================
    // Function Name: diff
    //   Description: Keep the state of the image between two frames.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[&self.image as &dyn Widget<Message, Theme, Renderer>]);
    }

    //==============================================================================================
    // Function Name: size
    //   Description: Define the size of the plot.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    //==============================================================================================
    // Function Name: layout
    //   Description: Take the largest space with the shape of the picture.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let image: &mut dyn Widget<Message, Theme, Renderer> = &mut self.image;
        let natural = image.layout(&mut tree.children[0], renderer, limits);
        let aspect = self.chart.data.as_ref().map_or(1.0, |data| data.aspect);
        let space = limits.max();
        let width = space.width.min(space.height * aspect);
        if width.is_finite() {
            layout::Node::new(Size::new(width, width / aspect))
        } else {
            natural
        }
    }

    //==============================================================================================
    // Function Name: update
    //   Description: Ask for a new frame while the mouse moves over the plot or leaves it.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        if !matches!(event, Event::Mouse(_)) {
            return;
        }
        let is_hovered = self
            .get_plot_bounds(layout.bounds())
            .is_some_and(|plot| cursor.is_over(plot));
        let state = tree.state.downcast_mut::<HoverState>();
        if is_hovered || state.is_hovered {
            shell.request_redraw();
        }
        state.is_hovered = is_hovered;
    }

    //==============================================================================================
    // Function Name: draw
    //   Description: Draw the picture with the values under the mouse over it.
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
        let image: &dyn Widget<Message, Theme, Renderer> = &self.image;
        image.draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
        let bounds = layout.bounds();
        let Some(plot) = self.get_plot_bounds(bounds) else {
            return;
        };
        let Some((position, reading)) = self.read(plot, cursor) else {
            return;
        };
        renderer.with_layer(*viewport, |renderer| {
            draw_marks(renderer, theme, plot, &reading);
        });
        renderer.with_layer(*viewport, |renderer| {
            draw_box(renderer, theme, (bounds, plot), position, &reading);
        });
    }
}

// Convert the Chart View into an Element===========================================================
impl<'a, Message, Renderer> From<ChartView> for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: image::Renderer<Handle = Handle> + text::Renderer<Font = Font> + 'a,
{
    //==============================================================================================
    // Function Name: from
    //   Description: Convert the chart view into a widget element.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn from(chart_view: ChartView) -> Self {
        Element::new(chart_view)
    }
}

//==================================================================================================
// Functions
//==================================================================================================
//==================================================================================================
// Function Name: get_point
//   Description: Get the point on the screen of a place in the plot area.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_point(plot: Rectangle, [across, up]: [f64; 2]) -> Point {
    Point::new(
        plot.x + across as f32 * plot.width,
        plot.y + (1.0 - up as f32) * plot.height,
    )
}

//==================================================================================================
// Function Name: fill
//   Description: Fill a rectangle on whole pixels.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn fill(renderer: &mut impl renderer::Renderer, bounds: Rectangle, color: Color) {
    let quad = renderer::Quad {
        bounds,
        snap: true,
        ..renderer::Quad::default()
    };
    renderer.fill_quad(quad, color);
}

//==================================================================================================
// Function Name: draw_marks
//   Description: Draw the rules through the place read and a dot on every value.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn draw_marks(
    renderer: &mut impl renderer::Renderer,
    theme: &Theme,
    plot: Rectangle,
    reading: &Reading,
) {
    let place = get_point(plot, reading.place);
    let upright = Rectangle {
        x: place.x.round(),
        width: 1.0,
        ..plot
    };
    let edge = if reading.is_cell {
        let level = Rectangle {
            y: place.y.round(),
            height: 1.0,
            ..plot
        };
        for rule in [upright, level] {
            if let Some(rule) = rule.expand(1.0).intersection(&plot) {
                fill(renderer, rule, CROSS_EDGE);
            }
        }
        fill(renderer, upright, CROSS);
        fill(renderer, level, CROSS);
        Color::WHITE
    } else {
        let color = theme.palette().text.scale_alpha(RULE_OPACITY);
        fill(renderer, upright, color);
        theme.palette().background
    };
    for mark in reading.rows.iter().filter_map(|row| row.mark) {
        let center = get_point(plot, mark.place);
        let quad = renderer::Quad {
            bounds: Rectangle {
                x: center.x - DOT_SIZE / 2.0,
                y: center.y - DOT_SIZE / 2.0,
                width: DOT_SIZE,
                height: DOT_SIZE,
            },
            border: border::rounded(DOT_SIZE / 2.0)
                .width(DOT_BORDER_WIDTH)
                .color(edge),
            ..renderer::Quad::default()
        };
        renderer.fill_quad(quad, mark.color);
    }
}

//==================================================================================================
// Function Name: get_text
//   Description: Get a line of the box.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_text<T>(content: T, font: Font) -> text::Text<T> {
    text::Text {
        content,
        bounds: Size::new(MAX_TEXT_WIDTH, ROW_HEIGHT),
        size: Pixels(TEXT_SIZE),
        line_height: text::LineHeight::default(),
        font,
        align_x: text::Alignment::Left,
        align_y: alignment::Vertical::Center,
        shaping: text::Shaping::Advanced,
        wrapping: text::Wrapping::None,
    }
}

//==================================================================================================
// Function Name: get_width
//   Description: Measure a line of the box.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_width<Renderer: text::Renderer<Font = Font>>(content: &str, font: Font) -> f32 {
    Renderer::Paragraph::with_text(get_text(content, font))
        .min_bounds()
        .width
        .ceil()
}

//==================================================================================================
// Function Name: get_box_bounds
//   Description: Place the box beside the mouse within the plot.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_box_bounds(
    (bounds, plot): (Rectangle, Rectangle),
    size: Size,
    across: f32,
    down: f32,
) -> Rectangle {
    let right = across + MOUSE_GAP;
    let last = bounds.x + bounds.width - EDGE_GAP - size.width;
    let x = if right <= last {
        right
    } else {
        across - MOUSE_GAP - size.width
    };
    Rectangle {
        x: x.min(last).max(bounds.x + EDGE_GAP).round(),
        y: (down - MOUSE_GAP - size.height)
            .max(plot.y + EDGE_GAP)
            .round(),
        width: size.width,
        height: size.height,
    }
}

//==================================================================================================
// Function Name: get_box_rows
//   Description: Get the rows that fit and the number left out keeping those next to the mouse.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn get_box_rows(rows: &[ReadingRow], up: f64, most: usize) -> (Vec<&ReadingRow>, usize) {
    if rows.len() <= most {
        return (rows.iter().collect(), 0);
    }

    // Keep One Row for the Number of Values Left Out===============================================
    let get_distance = |index: usize| {
        let mark = rows[index].mark;
        mark.map_or(f64::INFINITY, |mark| (mark.place[1] - up).abs())
    };
    let mut order: Vec<usize> = (0..rows.len()).collect();
    order.sort_by(|&first, &second| get_distance(first).total_cmp(&get_distance(second)));
    order.truncate(most.saturating_sub(1).max(1));
    order.sort_unstable();
    let kept: Vec<_> = order.into_iter().map(|index| &rows[index]).collect();
    let num_left = rows.len() - kept.len();
    (kept, num_left)
}

//==================================================================================================
// Function Name: draw_box
//   Description: Draw the names and the values in a box beside the mouse.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn draw_box<Renderer: text::Renderer<Font = Font>>(
    renderer: &mut Renderer,
    theme: &Theme,
    areas: (Rectangle, Rectangle),
    position: Point,
    reading: &Reading,
) {
    // Keep the Rows Which Fit between the Top of the Plot and the Bottom of the Picture============
    let [side, end] = BOX_PADDING;
    let (bounds, plot) = areas;
    let title = reading.title.as_deref();
    let num_title = usize::from(title.is_some());
    let room = bounds.y + bounds.height - plot.y - 2.0 * (EDGE_GAP + end);
    let most = ((room / ROW_HEIGHT) as usize).saturating_sub(num_title);
    let up = 1.0 - f64::from((position.y - plot.y) / plot.height);
    let (rows, num_left) = get_box_rows(&reading.rows, up, most);
    let rest = (num_left > 0).then(|| format!("{num_left} more"));

    // Fit the Box to Its Longest Name and Its Longest Value========================================
    let get_longest = |get: fn(&ReadingRow) -> &str, font| {
        rows.iter()
            .map(|row| get_width::<Renderer>(get(row), font))
            .fold(0.0, f32::max)
    };
    let names = get_longest(|row| &row.name, REGULAR);
    let values = get_longest(|row| &row.value, BOLD);
    let title_width = title.map_or(0.0, |title| get_width::<Renderer>(title, REGULAR));
    let num_row = rows.len() + num_title + usize::from(rest.is_some());
    let size = Size::new(
        (KEY_WIDTH + names + VALUE_GAP + values).max(title_width) + 2.0 * side,
        num_row as f32 * ROW_HEIGHT + 2.0 * end,
    );
    let across = get_point(plot, reading.place).x;
    let bounds = get_box_bounds(areas, size, across, position.y);

    // Raise the Box above the Card in the Dark Theme Too===========================================
    let look = get_menu_style(theme);
    let palette = theme.extended_palette();
    let surface = if palette.is_dark {
        palette.background.weak.color
    } else {
        palette.background.weakest.color
    };
    let quad = renderer::Quad {
        bounds,
        border: look.border,
        shadow: look.shadow,
        ..renderer::Quad::default()
    };
    renderer.fill_quad(quad, surface);

    // Write the Rows from Top to Bottom============================================================
    let ink = theme.palette().text;
    let quiet = ink.scale_alpha(NAME_OPACITY);
    let left = bounds.x + side;
    let mut middle = bounds.y + end + ROW_HEIGHT / 2.0;
    if let Some(title) = title {
        let line = get_text(title.to_string(), REGULAR);
        renderer.fill_text(line, Point::new(left, middle), quiet, bounds);
        middle += ROW_HEIGHT;
    }
    for row in rows {
        if let Some(mark) = row.mark {
            let size = if reading.is_cell {
                CELL_SIZE
            } else {
                STROKE_SIZE
            };
            let corner = Point::new(left, middle - size.height / 2.0);
            let quad = renderer::Quad {
                bounds: Rectangle::new(corner, size),
                border: border::rounded(size.height.min(6.0) / 2.0),
                shadow: Shadow::default(),
                ..renderer::Quad::default()
            };
            renderer.fill_quad(quad, mark.color);
        }
        let name = get_text(row.name.clone(), REGULAR);
        renderer.fill_text(name, Point::new(left + KEY_WIDTH, middle), quiet, bounds);
        let start = bounds.x + bounds.width - side - get_width::<Renderer>(&row.value, BOLD);
        let value = get_text(row.value.clone(), BOLD);
        renderer.fill_text(value, Point::new(start, middle), ink, bounds);
        middle += ROW_HEIGHT;
    }
    if let Some(rest) = rest {
        let line = get_text(rest, REGULAR);
        renderer.fill_text(line, Point::new(left + KEY_WIDTH, middle), quiet, bounds);
    }
}
