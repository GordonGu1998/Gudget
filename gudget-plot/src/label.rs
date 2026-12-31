//==================================================================================================
// Import
//==================================================================================================
// Import the Range of an Axis from the Standard Library============================================
use std::ops::Range;

//==================================================================================================
// Constants
//==================================================================================================
// Define the Fraction of the Range around an End Where No Round Colorbar Tick Is Placed============
const COLORBAR_END_GAP: f64 = 0.08;

// Define the Total Number of Digits of a Colorbar Label Counting the Minus Sign and the Digit 0====
const COLORBAR_MAX_DIGITS: f64 = 4.0;

// Define the Most Decimals a Label Takes to Tell Close Values Apart================================
const MAX_DECIMALS: f64 = 12.0;

// Define the Fewest and the Most Decimals Tried for a Label of an Axis with Round Values===========
const AXIS_DECIMALS: f64 = 6.0;

// Define the Relative Range Below Which a Field Only Holds Rounding Noise==========================
const FLAT_TOLERANCE: f64 = 1.0e-9;

// Define the Share of Its Value a Flat Field Is Given as a Range So the Colorbar Has a Length======
const FLAT_SHARE: f64 = 1.0e-6;

// Define the Limits of Small Values with a Power of Ten and of Values Read as Zero=================
const SMALL_VALUE: f64 = 1.0e-3;
const ZERO_VALUE: f64 = 1.0e-290;

// Define the Distance to a Power of Ten That a Label with Two Decimals Rounds Away=================
const ROUNDED_UP: f64 = 2.2e-4;

// Define the Values Read from a Plot without a Power of Ten and Their Digits=======================
const PLAIN_READINGS: Range<f64> = SMALL_VALUE..1.0e5;
const READING_DIGITS: i32 = 4;

//==================================================================================================
// State
//==================================================================================================
// Declare the Format of the Labels of One Scale====================================================
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LabelFormat {
    // Define the Power of Ten Taken Out of Every Label=============================================
    exponent: i32,

    // Define the Decimals of What Is Left==========================================================
    decimals: usize,
}

// Declare the Scale of a Colorbar with Its Ticks===================================================
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ColorScale {
    // Define the Smallest and the Largest Value Which Differ for a Flat Field Too==================
    pub(crate) low: f64,

    // Define the Highest Value=====================================================================
    pub(crate) high: f64,

    // Define the Values with a Label and How It Is Written=========================================
    pub(crate) ticks: Vec<f64>,

    // Define the Format of the Labels==============================================================
    format: LabelFormat,
}

//==================================================================================================
// Implementation
//==================================================================================================
impl LabelFormat {
    //==============================================================================================
    // Function Name: for_axis
    //   Description: Get the format of the labels of an axis with fixed decimals.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    pub(crate) fn for_axis(low: f64, high: f64) -> Self {
        let exponent = get_exponent(low.abs().max(high.abs()));
        Self {
            exponent,
            decimals: get_axis_decimals(get_scaled_value(high - low, exponent)),
        }
    }

    //==============================================================================================
    // Function Name: get_text
    //   Description: Write a value as a label of the scale.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    pub(crate) fn get_text(self, value: f64) -> String {
        let text = get_label_text(get_scaled_value(value, self.exponent), self.decimals);
        add_exponent(text, self.exponent)
    }
}

impl ColorScale {
    //==============================================================================================
    // Function Name: new
    //   Description: Get the scale of a field whose differences up to the noise do not count.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    pub(crate) fn new(low: f64, high: f64, noise: f64) -> Self {
        // Give a Flat Field a Short Range above Its Value==========================================
        let is_flat = is_flat_range(low, high, noise);
        let size = if low.abs() <= noise.max(ZERO_VALUE) {
            0.0
        } else {
            low.abs()
        };
        let (high, largest) = if is_flat {
            let length = if size > 0.0 { size } else { 1.0 };
            (low + FLAT_SHARE * length, size)
        } else {
            (high, low.abs().max(high.abs()))
        };

        // Label the Only Value of a Flat Field or the Ends with Round Values between Them==========
        let exponent = get_exponent(largest);
        let [shown_low, shown_high] = [low, high].map(|value| get_scaled_value(value, exponent));
        Self {
            low,
            high,
            ticks: if is_flat {
                vec![low]
            } else {
                get_colorbar_ticks(low, high)
            },
            format: LabelFormat {
                exponent,
                decimals: get_colorbar_decimals(shown_low, shown_high, is_flat),
            },
        }
    }

    //==============================================================================================
    // Function Name: get_text
    //   Description: Write a tick of the colorbar.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    pub(crate) fn get_text(&self, tick: f64) -> String {
        self.format.get_text(tick)
    }
}

//==================================================================================================
// Functions
//==================================================================================================
//==================================================================================================
// Function Name: get_colorbar_ticks
//   Description: Calculate the tick values of a colorbar with both range ends always labeled.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// The values to label on a colorbar, which are both ends and round values between them.
pub fn get_colorbar_ticks(min_val: f64, max_val: f64) -> Vec<f64> {
    // Return Only the Two Ends for a Range That Cannot Hold Round Values===========================
    let range = max_val - min_val;
    if !(range.is_finite() && range > ZERO_VALUE) {
        return vec![min_val, max_val];
    }

    // Choose the Round Step from One Two or Five Times a Power of Ten for Four Intervals or So=====
    let raw_step = range / 4.0;
    let magnitude = 10.0_f64.powf(raw_step.log10().floor());
    let fraction = raw_step / magnitude;
    let step = magnitude
        * if fraction < 1.5 {
            1.0
        } else if fraction < 3.5 {
            2.0
        } else if fraction < 7.5 {
            5.0
        } else {
            10.0
        };

    // Keep the Round Values Away from the Ends So Their Labels Never Touch the End Labels==========
    let gap = COLORBAR_END_GAP * range;
    let first = ((min_val + gap) / step).ceil() as i64;
    let last = ((max_val - gap) / step).floor() as i64;

    // Return the Minimum Round Values and Maximum==================================================
    let mut ticks = vec![min_val];
    ticks.extend((first..=last).map(|k| k as f64 * step));
    ticks.push(max_val);

    ticks
}

//==================================================================================================
// Function Name: get_colorbar_decimals
//   Description: Calculate the decimals of the colorbar labels to two significant digits.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_colorbar_decimals(min_val: f64, max_val: f64, is_flat: bool) -> usize {
    // Calculate the Decimals That Show Two Significant Digits of the Range=========================
    let needed = (2.0 - (max_val - min_val).log10().floor()).clamp(0.0, 6.0);

    // Count the Integer Digits of the Largest Value================================================
    let largest = min_val.abs().max(max_val.abs());
    let integer_digits = if largest < 1.0 {
        1.0
    } else {
        largest.log10().floor() + 1.0
    };

    // Subtract the Integer Digits and the Minus Sign from the Digit Budget=========================
    let sign_digits = if min_val < 0.0 { 1.0 } else { 0.0 };
    let budget = (COLORBAR_MAX_DIGITS - integer_digits - sign_digits).max(0.0);

    // Take More Decimals Than the Budget When the Round Values Would Read the Same=================
    let separating = if is_flat {
        0.0
    } else {
        (-(0.25 * (max_val - min_val)).log10().floor()).clamp(0.0, MAX_DECIMALS)
    };

    needed.min(budget).max(separating) as usize
}

//==================================================================================================
// Function Name: get_axis_decimals
//   Description: Calculate the decimals of the labels of an axis which grow as its span narrows.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_axis_decimals(span: f64) -> usize {
    if span >= 20.0 {
        0
    } else if span >= 2.0 {
        1
    } else {
        (1.0 - span.log10().floor()).clamp(2.0, MAX_DECIMALS) as usize
    }
}

//==================================================================================================
// Function Name: is_flat_range
//   Description: Tell whether a range is only the rounding noise of one value.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
pub(crate) fn is_flat_range(min_val: f64, max_val: f64, noise: f64) -> bool {
    let largest = min_val.abs().max(max_val.abs());
    (max_val - min_val).abs() <= (FLAT_TOLERANCE * largest).max(noise)
}

//==================================================================================================
// Function Name: get_flat_margin
//   Description: Get the space above and below the only value of a line.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
pub(crate) fn get_flat_margin(value: f64, noise: f64) -> f64 {
    let size = value.abs();
    if size <= noise.max(ZERO_VALUE) || size >= SMALL_VALUE {
        (10.0 * FLAT_TOLERANCE * size).max(1.0)
    } else {
        size
    }
}

//==================================================================================================
// Function Name: get_exponent
//   Description: Get the power of ten taken out of the labels of small values.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_exponent(largest: f64) -> i32 {
    if (ZERO_VALUE..SMALL_VALUE).contains(&largest) {
        (largest.log10() + ROUNDED_UP).floor() as i32
    } else {
        0
    }
}

//==================================================================================================
// Function Name: get_scaled_value
//   Description: Take a power of ten out of a value.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_scaled_value(value: f64, exponent: i32) -> f64 {
    value * 10.0_f64.powi(-exponent)
}

//==================================================================================================
// Function Name: add_exponent
//   Description: Write the power of ten behind a label other than zero.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn add_exponent(text: String, exponent: i32) -> String {
    if exponent == 0 {
        text
    } else if text.chars().all(|c| c == '0' || c == '.') {
        String::from("0")
    } else {
        format!("{text}e{exponent}")
    }
}

//==================================================================================================
// Function Name: get_label_text
//   Description: Write a value with fixed decimals and without the sign of a rounded zero.
//     Edit Date: Dec 26th, 2026.
//==================================================================================================
/// Writes a number with fixed decimals and never as a negative zero.
pub fn get_label_text(value: f64, decimals: usize) -> String {
    let text = format!("{value:.decimals$}");
    match text.strip_prefix('-') {
        Some(unsigned) if unsigned.chars().all(|c| c == '0' || c == '.') => unsigned.to_string(),
        _ => text,
    }
}

//==================================================================================================
// Function Name: format_axis_value
//   Description: Write a value on an axis with only the decimals it needs.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// Writes a number of an axis with only the decimals it needs.
///
/// The numbers of a very small range get a power of ten, such as `2e-6`.
pub fn format_axis_value(value: f64, range: &Range<f64>) -> String {
    // Take the Power of Ten Out of the Labels of a Small Axis======================================
    let exponent = get_exponent(range.start.abs().max(range.end.abs()));
    let value = get_scaled_value(value, exponent);
    let span = get_scaled_value((range.end - range.start).abs(), exponent);

    // Find the Fewest Decimals That Tell the Value from Its Neighbors==============================
    let most = (3.0 - span.log10().floor()).clamp(AXIS_DECIMALS, MAX_DECIMALS) as usize;
    let decimals = (0..most)
        .find(|&decimals| {
            let power = 10.0_f64.powi(decimals as i32);
            let gap = (value * power - (value * power).round()).abs();
            gap < 1.0e-5_f64.min(1.0e-3 * span * power)
        })
        .unwrap_or(most);
    add_exponent(get_label_text(value, decimals), exponent)
}

//==================================================================================================
// Function Name: get_reading_text
//   Description: Write a value with four digits and as zero beside a far larger one.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
pub(crate) fn get_reading_text(value: f64, largest: f64) -> String {
    let size = value.abs();
    if size <= FLAT_TOLERANCE * largest {
        String::from("0")
    } else if PLAIN_READINGS.contains(&size) {
        let decimals = READING_DIGITS - 1 - size.log10().floor() as i32;
        get_label_text(value, decimals.max(0) as usize)
    } else {
        format!("{value:.3e}")
    }
}
