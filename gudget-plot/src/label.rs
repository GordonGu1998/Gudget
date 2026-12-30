//==================================================================================================
// Constants
//==================================================================================================
// Define the Fraction of the Range around an End Where No Round Colorbar Tick Is Placed============
const COLORBAR_END_GAP: f64 = 0.08;

// Define the Total Number of Digits of a Colorbar Label Counting the Minus Sign and the Digit 0====
const COLORBAR_MAX_DIGITS: f64 = 4.0;

// Define the Most Decimals a Label Takes to Tell Close Values Apart================================
const MAX_DECIMALS: f64 = 9.0;

// Define the Relative Range Below Which a Field Only Holds Rounding Noise==========================
const FLAT_TOLERANCE: f64 = 1.0e-9;

//==================================================================================================
// Functions
//==================================================================================================
//==================================================================================================
// Function Name: get_colorbar_ticks
//   Description: Calculate the tick values of a colorbar with both range ends always labeled.
//     Edit Date: Oct 11th, 2026.
//==================================================================================================
pub fn get_colorbar_ticks(min_val: f64, max_val: f64) -> Vec<f64> {
    // Return Only the Two Ends for a Range That Cannot Hold Round Values===========================
    let range = max_val - min_val;
    if !(range.is_finite() && range > 0.0) {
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
//     Edit Date: Dec 26th, 2026.
//==================================================================================================
pub fn get_colorbar_decimals(min_val: f64, max_val: f64, is_flat: bool) -> usize {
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
//     Edit Date: Dec 26th, 2026.
//==================================================================================================
pub fn get_axis_decimals(span: f64) -> usize {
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
//   Description: Tell whether a range in the unit shown is only the rounding noise of one value.
//     Edit Date: Dec 26th, 2026.
//==================================================================================================
pub fn is_flat_range(min_val: f64, max_val: f64) -> bool {
    let largest = min_val.abs().max(max_val.abs()).max(1.0);
    (max_val - min_val).abs() <= FLAT_TOLERANCE * largest
}

//==================================================================================================
// Function Name: get_label_text
//   Description: Write a value with fixed decimals and without the sign of a rounded zero.
//     Edit Date: Dec 26th, 2026.
//==================================================================================================
pub fn get_label_text(value: f64, decimals: usize) -> String {
    let text = format!("{value:.decimals$}");
    match text.strip_prefix('-') {
        Some(unsigned) if unsigned.chars().all(|c| c == '0' || c == '.') => unsigned.to_string(),
        _ => text,
    }
}
