//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Rayon Library=========================================================
use rayon::prelude::*;

// Import Components from the Plotters Library======================================================
use plotters::coord::CoordTranslate;
use plotters::drawing::DrawingArea;
use plotters::prelude::DrawingBackend;

// Import Types from the Standard Library===========================================================
use std::ops::Range;

//==================================================================================================
// State
//==================================================================================================
// Declare the Pixel Edges of the Columns and the Rows of the Cells of a Heatmap====================
pub struct CellEdges {
    // Define the Pixel Edge of Every Column and of Every Row Clamped to the Plotting Area==========
    x: Vec<i32>,

    // Define the Rows of the Edges along Y=========================================================
    y: Vec<i32>,
}

//==================================================================================================
// Implementation
//==================================================================================================
impl CellEdges {
    //==============================================================================================
    // Function Name: new
    //   Description: Map the edges of the cells to pixels the way the chart maps a rectangle.
    //     Edit Date: Nov 23rd, 2026.
    //==============================================================================================
    pub fn new<DB, CT>(
        area: &DrawingArea<DB, CT>,
        (x_range, y_range): (&Range<f64>, &Range<f64>),
        (num_x, num_y): (usize, usize),
    ) -> Self
    where
        DB: DrawingBackend,
        CT: CoordTranslate<From = (f64, f64)>,
    {
        // Share the Bit Identical Edge Expressions of the Cells and Clamp as the Chart Does========
        let (x_pixels, y_pixels) = area.get_pixel_range();
        let dx = (x_range.end - x_range.start) / num_x as f64;
        let dy = (y_range.end - y_range.start) / num_y as f64;
        let x = (0..=num_x)
            .map(|k| {
                let edge = area.map_coordinate(&(x_range.start + k as f64 * dx, y_range.start));
                edge.0.min(x_pixels.end).max(x_pixels.start)
            })
            .collect();
        let y = (0..=num_y)
            .map(|k| {
                let edge = area.map_coordinate(&(x_range.start, y_range.start + k as f64 * dy));
                edge.1.min(y_pixels.end).max(y_pixels.start)
            })
            .collect();
        Self { x, y }
    }

    //==============================================================================================
    // Function Name: get_spans
    //   Description: Find for every pixel line the first and the last cell line that covers it.
    //     Edit Date: Nov 23rd, 2026.
    //==============================================================================================
    fn get_spans(edges: &[i32], size: usize) -> Vec<Option<(usize, usize)>> {
        let mut spans: Vec<Option<(usize, usize)>> = vec![None; size];
        for (cell, pair) in edges.windows(2).enumerate() {
            let low = pair[0].min(pair[1]).max(0) as usize;
            let high = (pair[0].max(pair[1]).max(0) as usize).min(size);
            for span in spans.iter_mut().take(high).skip(low) {
                *span = Some(span.map_or((cell, cell), |(first, last)| {
                    (first.min(cell), last.max(cell))
                }));
            }
        }
        spans
    }

    //==============================================================================================
    // Function Name: covers
    //   Description: Tell whether the cells between two edges cover a pixel line.
    //     Edit Date: Nov 23rd, 2026.
    //==============================================================================================
    fn covers(edges: &[i32], cell: usize, line: i32) -> bool {
        let (first, second) = (edges[cell], edges[cell + 1]);
        first.min(second) <= line && line < first.max(second)
    }

    //==============================================================================================
    // Function Name: paint
    //   Description: Paint the cells into an RGB buffer where the last cell drawn wins a pixel.
    //     Edit Date: Nov 23rd, 2026.
    //==============================================================================================
    pub fn paint(&self, rgb: &mut [u8], (width, height): (u32, u32), colors: &[[u8; 4]]) {
        // Find the Cells That Cover Each Pixel Column and Each Pixel Row===========================
        let (width, height) = (width as usize, height as usize);
        if width == 0 || colors.is_empty() {
            return;
        }
        let num_y = self.y.len() - 1;
        let columns = Self::get_spans(&self.x, width);
        let rows = Self::get_spans(&self.y, height);

        // Give Every Pixel the Last Cell in the Order of Drawing among the Cells with a Color======
        rgb.par_chunks_exact_mut(3 * width)
            .enumerate()
            .for_each(|(row, line)| {
                let Some((y_first, y_last)) = rows[row] else {
                    return;
                };
                for (column, pixel) in line.as_chunks_mut::<3>().0.iter_mut().enumerate() {
                    let Some((x_first, x_last)) = columns[column] else {
                        continue;
                    };
                    'search: for x in (x_first..=x_last).rev() {
                        if !Self::covers(&self.x, x, column as i32) {
                            continue;
                        }
                        for y in (y_first..=y_last).rev() {
                            if !Self::covers(&self.y, y, row as i32) {
                                continue;
                            }
                            let color = colors[x * num_y + y];
                            if color[3] != 0 {
                                pixel.copy_from_slice(&color[..3]);
                                break 'search;
                            }
                        }
                    }
                }
            });
    }
}
