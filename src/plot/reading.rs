//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::Color;
use iced::widget::image::Handle;

// Import Components from the Ndarray Library=======================================================
use ndarray::Array2;

// Import the Shared Pointer from the Standard Library==============================================
use std::sync::Arc;

// Import the Axes the Labels and the Colors========================================================
use super::axis::Axis;
use super::chart::empty_handle;
use super::colormap::ColorMap;
use super::label::{ColorScale, get_reading_text};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Farthest Point of an Unordered Line That Still Counts as a Share of the Axis==========
const MAX_POINT_DISTANCE: f64 = 0.01;

// Define the Text of a Cell without a Value========================================================
const NO_VALUE: &str = "–";

//==================================================================================================
// State
//==================================================================================================
// Declare a Drawn Plot That Knows the Values behind Its Pixels=====================================
/// A drawn plot that knows its values. It is cheap to clone.
#[derive(Clone)]
pub struct Chart {
    // Define the Picture===========================================================================
    handle: Handle,

    // Define the Values Which Are Missing When the Drawing Failed==================================
    pub(crate) data: Option<Arc<ChartData>>,
}

// Declare the Values of a Drawn Plot===============================================================
pub(crate) struct ChartData {
    // Define the Left the Top the Right and the Bottom of the Plot Area as Shares of the Picture===
    pub(crate) area: [f32; 4],

    // Define the Width over the Height of the Picture==============================================
    pub(crate) aspect: f32,

    // Define the Two Axes with Their Names and Units===============================================
    pub(crate) axes: [Axis; 2],

    // Define the Names of the Horizontal and the Vertical Axis=====================================
    pub(crate) names: [Name; 2],

    // Define What the Plot Shows===================================================================
    pub(crate) content: Content,
}

// Declare a Name with Its Unit=====================================================================
pub(crate) struct Name {
    // Define the Words of the Name=================================================================
    text: String,

    // Define the Unit without Its Brackets=========================================================
    unit: String,
}

// Declare the Content of a Plot====================================================================
pub(crate) enum Content {
    // Define the Lines of a Plot===================================================================
    Lines(Vec<LineValues>),

    // Define the Cells of a Heatmap================================================================
    Table(TableValues),
}

// Declare the Points of a Line in the Order of the Horizontal Axis=================================
pub(crate) struct LineValues {
    // Define the Name of the Line==================================================================
    name: String,

    // Define the Color of the Line=================================================================
    color: Color,

    // Define the Points from Left to Right=========================================================
    points: Vec<LinePoint>,

    // Define Whether the Line Never Turns Back So It Has One Value at Every Place==================
    is_ordered: bool,
}

// Declare a Point with Its Places on the Axes and Its Values=======================================
#[derive(Clone, Copy)]
struct LinePoint {
    // Define the Place on the Plot from 0 to 1=====================================================
    place: [f64; 2],

    // Define the Values of the Point===============================================================
    value: [f64; 2],
}

// Declare the Cells of a Heatmap in the Unit Shown=================================================
pub(crate) struct TableValues {
    // Define the Value of Every Cell===============================================================
    pub(crate) values: Array2<f64>,

    // Define the Name of the Values================================================================
    pub(crate) name: Name,

    // Define the Colors of the Values==============================================================
    pub(crate) colormap: ColorMap,

    // Define the Lowest and the Highest Value======================================================
    pub(crate) scale: ColorScale,
}

// Declare What a Plot Shows at One Place===========================================================
/// What a plot shows at one place.
#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    // Define the Place Read as Shares of the Plot Area from the Left and from the Bottom===========
    /// The place, as shares of the plot area from its left and its bottom.
    pub place: [f64; 2],

    // Define the Value of the Horizontal Axis above the Values of Lines============================
    /// The value of the horizontal axis, for a line plot.
    pub title: Option<String>,

    // Define the Values============================================================================
    /// The values, one per line of a line plot.
    pub rows: Vec<ReadingRow>,

    // Define Whether the Place Is a Cell of a Heatmap==============================================
    /// Whether the values belong to a cell of a heatmap.
    pub is_cell: bool,
}

// Declare a Value with Its Name and the Mark It Belongs To=========================================
/// One value with its name.
#[derive(Debug, Clone, PartialEq)]
pub struct ReadingRow {
    // Define the Name of the Value=================================================================
    /// The name of the value.
    pub name: String,

    // Define the Value as a Text===================================================================
    /// The value as a text, with its unit.
    pub value: String,

    // Define the Color and the Place of the Value in the Plot======================================
    /// The color and the place of the value in the plot.
    pub mark: Option<Mark>,
}

// Declare the Color and the Place of a Mark in the Plot Area=======================================
/// The color and the place of a value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mark {
    // Define the Color of the Line or the Cell=====================================================
    /// The color of the line or the cell.
    pub color: Color,

    // Define the Place of the Value on the Plot====================================================
    /// The place, as shares of the plot area from its left and its bottom.
    pub place: [f64; 2],
}

//==================================================================================================
// Implementation
//==================================================================================================
impl Default for Chart {
    //==============================================================================================
    // Default Structure
    //==============================================================================================
    fn default() -> Self {
        Self {
            handle: empty_handle(),
            data: None,
        }
    }
}

impl Chart {
    //==============================================================================================
    // New Structure
    //==============================================================================================
    pub(crate) fn new(handle: Handle, data: ChartData) -> Self {
        Self {
            handle,
            data: Some(Arc::new(data)),
        }
    }

    //==============================================================================================
    // Function Name: get_handle
    //   Description: Get the picture of the plot.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    /// The picture of the plot.
    pub fn get_handle(&self) -> Handle {
        self.handle.clone()
    }

    //==============================================================================================
    // Function Name: read
    //   Description: Read the values at a place given as two shares of the plot area.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    /// The values at a place, given as shares of the plot area from its left and its bottom.
    ///
    /// It is `None` outside the plot area.
    pub fn read(&self, place: [f64; 2]) -> Option<Reading> {
        let data = self.data.as_ref()?;
        if !place.iter().all(|share| (0.0..=1.0).contains(share)) {
            return None;
        }
        match &data.content {
            Content::Lines(lines) => data.read_lines(lines, place),
            Content::Table(table) => data.read_table(table, place),
        }
    }
}

impl ChartData {
    //==============================================================================================
    // Function Name: read_lines
    //   Description: Read every line at the point nearest along the horizontal axis.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn read_lines(&self, lines: &[LineValues], place: [f64; 2]) -> Option<Reading> {
        let distance = |point: &LinePoint| (point.place[0] - place[0]).abs();
        let nearest = lines
            .iter()
            .filter_map(|line| line.get_nearest(place[0]))
            .min_by(|a, b| distance(a).total_cmp(&distance(b)))?;
        let [across, _] = nearest.place;
        let rows = lines
            .iter()
            .filter_map(|line| {
                let point = line.get_point(across, &self.axes)?;
                Some(ReadingRow {
                    name: line.name.clone(),
                    value: self.names[1].add_unit(self.axes[1].get_reading(point.value[1])),
                    mark: Some(Mark {
                        color: line.color,
                        place: point.place,
                    }),
                })
            })
            .collect();
        let value = self.axes[0].get_reading(nearest.value[0]);
        Some(Reading {
            place: [across, place[1]],
            title: Some(format!(
                "{} {}",
                self.names[0].text,
                self.names[0].add_unit(value)
            )),
            rows,
            is_cell: false,
        })
    }

    //==============================================================================================
    // Function Name: read_table
    //   Description: Read the cell of a heatmap with the middle of its two sides.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn read_table(&self, table: &TableValues, place: [f64; 2]) -> Option<Reading> {
        let (num_x, num_y) = table.values.dim();
        let get_index = |share: f64, count: usize| {
            ((share * count as f64) as usize).min(count.saturating_sub(1))
        };
        let index = [get_index(place[0], num_x), get_index(place[1], num_y)];
        let value = *table.values.get(index)?;
        let get_row = |side: usize, count: usize| {
            let middle = (index[side] as f64 + 0.5) / count as f64;
            let axis = &self.axes[side];
            ReadingRow {
                name: self.names[side].text.clone(),
                value: self.names[side].add_unit(axis.get_reading(axis.get_value(middle))),
                mark: None,
            }
        };

        // Show the Color of the Cell beside Its Value==============================================
        let ColorScale { low, high, .. } = table.scale;
        let mark = value.is_finite().then(|| {
            let share = ((value - low) / (high - low)).clamp(0.0, 1.0);
            let [red, green, blue] = table.colormap.get_rgb(share);
            Mark {
                color: Color::from_rgb8(red, green, blue),
                place,
            }
        });
        let text = if value.is_finite() {
            let text = get_reading_text(value, low.abs().max(high.abs()));
            table.name.add_unit(text)
        } else {
            String::from(NO_VALUE)
        };
        let row = ReadingRow {
            name: table.name.text.clone(),
            value: text,
            mark,
        };
        Some(Reading {
            place,
            title: None,
            rows: vec![get_row(0, num_x), get_row(1, num_y), row],
            is_cell: true,
        })
    }
}

impl Name {
    //==============================================================================================
    // New Structure
    //==============================================================================================
    pub(crate) fn new(label: &str) -> Self {
        let (text, unit) = label
            .strip_suffix(']')
            .and_then(|label| label.rsplit_once(" ["))
            .unwrap_or((label, ""));
        Self {
            text: text.to_string(),
            unit: unit.to_string(),
        }
    }

    //==============================================================================================
    // Function Name: add_unit
    //   Description: Write the unit behind a value.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn add_unit(&self, value: String) -> String {
        if self.unit.is_empty() {
            value
        } else {
            format!("{value} {}", self.unit)
        }
    }
}

impl LineValues {
    //==============================================================================================
    // New Structure
    //==============================================================================================
    pub(crate) fn new(name: &str, color: Color, points: &[(f64, f64)], axes: &[Axis; 2]) -> Self {
        let mut points: Vec<LinePoint> = points
            .iter()
            .map(|&(x, y)| LinePoint {
                place: [axes[0].get_place(x), axes[1].get_place(y)],
                value: [x, y],
            })
            .collect();

        // Turn a Line That Runs to the Left Around and Sort One That Turns Back====================
        let is_ordered = if points.is_sorted_by(|a, b| a.value[0] <= b.value[0]) {
            true
        } else if points.is_sorted_by(|a, b| a.value[0] >= b.value[0]) {
            points.reverse();
            true
        } else {
            points.sort_by(|a, b| a.value[0].total_cmp(&b.value[0]));
            false
        };
        Self {
            name: name.to_string(),
            color,
            points,
            is_ordered,
        }
    }

    //==============================================================================================
    // Function Name: get_neighbors
    //   Description: Get the last point before a place and the first one from it on.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn get_neighbors(&self, across: f64) -> [Option<LinePoint>; 2] {
        let next = self.points.partition_point(|point| point.place[0] < across);
        let before = next.checked_sub(1).and_then(|last| self.points.get(last));
        [before.copied(), self.points.get(next).copied()]
    }

    //==============================================================================================
    // Function Name: get_nearest
    //   Description: Get the point nearest to a place along the horizontal axis.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn get_nearest(&self, across: f64) -> Option<LinePoint> {
        let distance = |point: &LinePoint| (point.place[0] - across).abs();
        self.get_neighbors(across)
            .into_iter()
            .flatten()
            .min_by(|a, b| distance(a).total_cmp(&distance(b)))
    }

    //==============================================================================================
    // Function Name: get_point
    //   Description: Get the point of the drawn line at a place or none beyond its ends.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn get_point(&self, across: f64, axes: &[Axis; 2]) -> Option<LinePoint> {
        let nearest = self.get_nearest(across)?;
        if nearest.place[0] == across {
            return Some(nearest);
        }
        if !self.is_ordered {
            let distance = (nearest.place[0] - across).abs();
            return (distance <= MAX_POINT_DISTANCE).then_some(nearest);
        }

        // Follow the Straight Piece between the Two Neighbors======================================
        let [Some(before), Some(after)] = self.get_neighbors(across) else {
            return None;
        };
        let share = (across - before.place[0]) / (after.place[0] - before.place[0]);
        let place = [
            across,
            before.place[1] + share * (after.place[1] - before.place[1]),
        ];
        Some(LinePoint {
            place,
            value: [axes[0].get_value(place[0]), axes[1].get_value(place[1])],
        })
    }
}
