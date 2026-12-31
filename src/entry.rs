//==================================================================================================
// Function Name: validate_integer_input
//   Description: Parse and clamp an integer text input and revert to the previous value if invalid.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// Reads a whole number and keeps it between `min` and `max`.
///
/// Returns the value and the text for the box. A text that is no number brings the previous value
/// back.
pub fn validate_integer_input<T>(text: &str, previous_value: T, min: T, max: T) -> (T, String)
where
    T: std::str::FromStr + Ord + Copy + ToString,
{
    match text.trim().parse::<T>() {
        Ok(parsed) => {
            let value = parsed.max(min).min(max);
            (value, value.to_string())
        }
        Err(_) => (previous_value, previous_value.to_string()),
    }
}

//==================================================================================================
// Function Name: get_unit_text
//   Description: Write an SI value in the unit of its text box with three decimals.
//     Edit Date: Oct 22nd, 2026.
//==================================================================================================
/// Writes a value in the unit of its box with three decimals.
///
/// `to_si` is the size of that unit in SI.
pub fn get_unit_text(value_si: f64, to_si: f64) -> String {
    format!("{:.3}", value_si / to_si)
}

//==================================================================================================
// Function Name: validate_positive_float
//   Description: Parse a positive SI float and revert to the previous display value if invalid.
//     Edit Date: Oct 11th, 2026.
//==================================================================================================
/// Reads a number greater than zero in the unit of its box.
///
/// Returns the SI value and the text for the box. An invalid text brings the previous value back.
pub fn validate_positive_float(
    text: &str,
    previous_si_value: f64,
    to_si: impl Fn(f64) -> f64,
    to_unit: impl Fn(f64) -> f64,
) -> (f64, String) {
    validate_si_float(text, previous_si_value, to_si, to_unit, |v| {
        v.is_finite() && v > 0.0
    })
}

//==================================================================================================
// Function Name: validate_non_negative_float
//   Description: Parse a finite non negative SI float and revert when invalid.
//     Edit Date: Oct 11th, 2026.
//==================================================================================================
/// Reads a number of zero or more in the unit of its box.
///
/// Returns the SI value and the text for the box. An invalid text brings the previous value back.
pub fn validate_non_negative_float(
    text: &str,
    previous_si_value: f64,
    to_si: impl Fn(f64) -> f64,
    to_unit: impl Fn(f64) -> f64,
) -> (f64, String) {
    validate_si_float(text, previous_si_value, to_si, to_unit, |v| {
        v.is_finite() && v >= 0.0
    })
}

//==================================================================================================
// Function Name: validate_si_float
//   Description: Parse a float and keep the stored value unless a new valid text is entered.
//     Edit Date: Nov 27th, 2026.
//==================================================================================================
/// Reads a number in the unit of its box and accepts it when `is_valid` does.
///
/// Returns the SI value and the text for the box. An invalid text brings the previous value back.
/// The box shows three decimals, and a text left as it was keeps every digit of the stored value.
pub fn validate_si_float(
    text: &str,
    previous_si_value: f64,
    to_si: impl Fn(f64) -> f64,
    to_unit: impl Fn(f64) -> f64,
    is_valid: impl Fn(f64) -> bool,
) -> (f64, String) {
    // Write the Stored Value as Its Box Shows It with Three Decimals===============================
    let typed = text.trim();
    let shown = format!("{:.3}", to_unit(previous_si_value));

    // Keep Every Digit of the Stored Value While the Box Still Shows It Rounded====================
    match typed.parse::<f64>() {
        Ok(parsed) if typed != shown && is_valid(to_si(parsed)) => {
            // Write the New Value Exactly as the Next Entry Will Compare It========================
            let value = to_si(parsed);
            (value, format!("{:.3}", to_unit(value)))
        }
        _ => (previous_si_value, shown),
    }
}

//==================================================================================================
// Function Name: validate_fraction
//   Description: Parse a finite float from zero to one and revert when invalid.
//     Edit Date: Nov 27th, 2026.
//==================================================================================================
/// Reads a number from 0 to 1.
///
/// Returns the value and the text for the box. An invalid text brings the previous value back.
pub fn validate_fraction(text: &str, previous_value: f64) -> (f64, String) {
    validate_si_float(
        text,
        previous_value,
        |v| v,
        |v| v,
        |v| (0.0..=1.0).contains(&v),
    )
}

//==================================================================================================
// Function Name: validate_float_range
//   Description: Parse a finite float within a range and revert when invalid.
//     Edit Date: Nov 27th, 2026.
//==================================================================================================
/// Reads a number above `lower_exclusive` and up to `upper_inclusive`.
///
/// Returns the value and the text for the box. An invalid text brings the previous value back.
pub fn validate_float_range(
    text: &str,
    previous_value: f64,
    lower_exclusive: f64,
    upper_inclusive: f64,
) -> (f64, String) {
    validate_si_float(
        text,
        previous_value,
        |v| v,
        |v| v,
        |v| v > lower_exclusive && v <= upper_inclusive && v.is_finite(),
    )
}
