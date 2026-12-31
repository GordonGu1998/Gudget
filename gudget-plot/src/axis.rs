//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Plotters Library======================================================
use plotters::coord::ranged1d::{
    BoldPoints, DefaultFormatting, KeyPointHint, KeyPointWeight, Ranged,
};
use plotters::coord::types::RangedCoordf64;

// Import Components from the Standard Library======================================================
use std::fmt::{self, Display, Formatter};
use std::ops::Range;

// Import the Labels of the Axes from the Label Module==============================================
use crate::label::{LabelFormat, format_axis_value, get_reading_text};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Most Labels of an Axis================================================================
pub(crate) const MAX_LABEL_COUNT: usize = 11;

// Define the Most Decades with a Label Each and the Fewest Labeled Only by Powers of Ten===========
const MAX_LABELED_DECADES: f64 = 8.0;
const MIN_POWER_DECADES: f64 = 2.0;

// Define the Rounding of a Tick at the End of an Axis==============================================
const END_TOLERANCE: f64 = 1.0e-9;

// Define the Steps within a Decade with a Label and with a Line of the Grid========================
const SHORT_LABEL_STEPS: [f64; 5] = [1.0, 2.0, 3.0, 5.0, 7.0];
const LABEL_STEPS: [f64; 3] = [1.0, 2.0, 5.0];
const GRID_STEPS: [f64; 9] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];

//==================================================================================================
// Options
//==================================================================================================
// Declare the Scales of an Axis====================================================================
/// The scale of an axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Scale {
    // Define the Scale with Equal Steps============================================================
    /// Equal steps have equal lengths.
    #[default]
    Linear,

    // Define the Scale with Equal Factors Which Leaves Out Zero and Negative Values================
    /// Equal factors have equal lengths. Zero and negative values are left out.
    Logarithmic,
}

//==================================================================================================
// State
//==================================================================================================
// Declare the Range and the Scale of an Axis=======================================================
#[derive(Debug, Clone, Default)]
pub(crate) struct Axis {
    // Define the First and the Last Value==========================================================
    pub(crate) range: Range<f64>,

    // Define the Scale between Them================================================================
    pub(crate) scale: Scale,
}

//==================================================================================================
// Implementation
//==================================================================================================
impl Scale {
    // Define the List of Options to Populate a Menu================================================
    /// Every scale, for a dropdown.
    pub const ALL: [Self; 2] = [Self::Linear, Self::Logarithmic];

    //==============================================================================================
    // Function Name: get_even
    //   Description: Turn a value into one with equal steps along the axis.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    pub(crate) fn get_even(self, value: f64) -> f64 {
        match self {
            Self::Linear => value,
            Self::Logarithmic => value.log10(),
        }
    }

    //==============================================================================================
    // Function Name: get_value
    //   Description: Turn a value with equal steps back into the one shown.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    pub(crate) fn get_value(self, even: f64) -> f64 {
        match self {
            Self::Linear => even,
            Self::Logarithmic => 10.0_f64.powf(even),
        }
    }

    //==============================================================================================
    // Function Name: has_place
    //   Description: Tell whether a value has a place on the axis.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    pub(crate) fn has_place(self, value: f64) -> bool {
        value.is_finite() && (self == Self::Linear || value > 0.0)
    }
}

// Define the Implementation of the Display Trait===================================================
impl Display for Scale {
    //==============================================================================================
    // Function Name: fmt
    //   Description: Write the display name of the scale.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Linear => "Linear",
            Self::Logarithmic => "Logarithmic",
        })
    }
}

impl Axis {
    //==============================================================================================
    // Function Name: get_even_range
    //   Description: Get the ends of the axis in equal steps.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    pub(crate) fn get_even_range(&self) -> Range<f64> {
        self.scale.get_even(self.range.start)..self.scale.get_even(self.range.end)
    }

    //==============================================================================================
    // Function Name: get_place
    //   Description: Get the place of a value from zero at the start to one at the end.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    pub(crate) fn get_place(&self, value: f64) -> f64 {
        let Range { start, end } = self.get_even_range();
        (self.scale.get_even(value) - start) / (end - start)
    }

    //==============================================================================================
    // Function Name: get_value
    //   Description: Get the value at a place from zero at the start to one at the end.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    pub(crate) fn get_value(&self, place: f64) -> f64 {
        let Range { start, end } = self.get_even_range();
        self.scale.get_value(start + place * (end - start))
    }

    //==============================================================================================
    // Function Name: get_steps
    //   Description: Get the values at some steps of every decade within the axis.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn get_steps(&self, steps: &[f64], every: i32) -> Vec<f64> {
        let Range { start, end } = self.get_even_range();
        let low = self.range.start * (1.0 - END_TOLERANCE);
        let high = self.range.end * (1.0 + END_TOLERANCE);
        (start.floor() as i32..=end.ceil() as i32)
            .filter(|decade| decade.rem_euclid(every) == 0)
            .flat_map(|decade| steps.iter().map(move |step| step * 10.0_f64.powi(decade)))
            .filter(|value| (low..=high).contains(value))
            .collect()
    }

    //==============================================================================================
    // Function Name: is_even
    //   Description: Tell whether the labels stand at equal steps as on any short axis.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    pub(crate) fn is_even(&self) -> bool {
        self.scale == Scale::Linear || self.get_steps(&LABEL_STEPS, 1).len() < 2
    }

    //==============================================================================================
    // Function Name: get_decades
    //   Description: Get the number of decades between the ends of a logarithmic axis.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn get_decades(&self) -> f64 {
        let Range { start, end } = self.get_even_range();
        end - start
    }

    //==============================================================================================
    // Function Name: get_label
    //   Description: Write a tick of the axis which is a power of ten on a long logarithmic one.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    pub(crate) fn get_label(&self, value: f64) -> String {
        match self.scale {
            Scale::Linear => {
                LabelFormat::for_axis(self.range.start, self.range.end).get_text(value)
            }
            Scale::Logarithmic if self.get_decades() < MIN_POWER_DECADES => {
                format_axis_value(value, &self.range)
            }
            Scale::Logarithmic => get_power_text(value.log10().round() as i32),
        }
    }

    //==============================================================================================
    // Function Name: get_longest_label
    //   Description: Get the longest label along the axis.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    pub(crate) fn get_longest_label(&self) -> String {
        self.key_points(BoldPoints(MAX_LABEL_COUNT))
            .into_iter()
            .map(|value| self.get_label(value))
            .max_by_key(|label| label.chars().count())
            .unwrap_or_default()
    }

    //==============================================================================================
    // Function Name: get_reading
    //   Description: Write a value read from the axis with four digits.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    pub(crate) fn get_reading(&self, value: f64) -> String {
        let largest = match self.scale {
            Scale::Linear => self.range.start.abs().max(self.range.end.abs()),
            Scale::Logarithmic => 0.0,
        };
        get_reading_text(value, largest)
    }
}

impl Ranged for Axis {
    type FormatOption = DefaultFormatting;
    type ValueType = f64;

    //==============================================================================================
    // Function Name: map
    //   Description: Get the pixel of a value.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn map(&self, value: &f64, limit: (i32, i32)) -> i32 {
        RangedCoordf64::from(self.get_even_range()).map(&self.scale.get_even(*value), limit)
    }

    //==============================================================================================
    // Function Name: key_points
    //   Description: Get the values with a label or with a line of the grid.
    //     Edit Date: Dec 31st, 2026.
    //==============================================================================================
    fn key_points<Hint: KeyPointHint>(&self, hint: Hint) -> Vec<f64> {
        if self.is_even() {
            return RangedCoordf64::from(self.range.clone()).key_points(hint);
        }

        // Label Every Few Decades of a Very Long Axis==============================================
        let decades = self.get_decades();
        let every = (decades / MAX_LABELED_DECADES).ceil() as i32;
        match hint.weight() {
            KeyPointWeight::Any if every == 1 => self.get_steps(&GRID_STEPS, 1),
            KeyPointWeight::Any => self.get_steps(&[1.0], 1),
            KeyPointWeight::Bold if decades < 1.0 => self.get_steps(&SHORT_LABEL_STEPS, 1),
            KeyPointWeight::Bold if decades < MIN_POWER_DECADES => self.get_steps(&LABEL_STEPS, 1),
            KeyPointWeight::Bold => self.get_steps(&[1.0], every),
        }
    }

    //==============================================================================================
    // Function Name: range
    //   Description: Get the ends of the axis.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn range(&self) -> Range<f64> {
        self.range.clone()
    }
}

//==================================================================================================
// Functions
//==================================================================================================
//==================================================================================================
// Function Name: get_power_text
//   Description: Write a power of ten with a raised exponent.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
pub(crate) fn get_power_text(exponent: i32) -> String {
    let mut text = String::from("10");
    text.extend(exponent.to_string().chars().map(|digit| match digit {
        '-' => '⁻',
        '0' => '⁰',
        '1' => '¹',
        '2' => '²',
        '3' => '³',
        '4' => '⁴',
        '5' => '⁵',
        '6' => '⁶',
        '7' => '⁷',
        '8' => '⁸',
        _ => '⁹',
    }));
    text
}
