//==================================================================================================
// Import
//==================================================================================================
// Import Components from the Iced Library==========================================================
use iced::Task;
use iced::advanced::widget::operate;

// Import the Question to the Box with the Cursor===================================================
use crate::focus::Confirm;

//==================================================================================================
// Constants
//==================================================================================================
// Define the Fewest Decimals of a Text and the Most Before It Turns into a Power of Ten============
const DECIMALS: usize = 3;
const MAX_DECIMALS: usize = 20;
const LONG_TEXT: usize = 12;

// Define the Digits of a Number in the Computer and the Difference between Two Equal Ones==========
const DIGITS: usize = 17;
const SAME: f64 = 1.0e-15;

//==================================================================================================
// Functions
//==================================================================================================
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
// Function Name: get_exact_text
//   Description: Write a value with every digit it needs to be read back as it is.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_exact_text(
    value_si: f64,
    to_si: impl Fn(f64) -> f64,
    to_unit: impl Fn(f64) -> f64,
) -> String {
    let value = to_unit(value_si);
    let is_exact = |text: &String| {
        text.parse::<f64>()
            .is_ok_and(|read| (to_si(read) - value_si).abs() <= SAME * value_si.abs())
    };
    let plain = (DECIMALS..=MAX_DECIMALS)
        .map(|decimals| format!("{value:.decimals$}"))
        .find(is_exact);

    // Write a Long Text as a Power of Ten If That Is Shorter=======================================
    match plain {
        Some(text) if text.len() <= LONG_TEXT => text,
        plain => (0..DIGITS)
            .map(|digits| format!("{value:.digits$e}"))
            .find(is_exact)
            .into_iter()
            .chain(plain)
            .min_by_key(String::len)
            .unwrap_or_else(|| value.to_string()),
    }
}

//==================================================================================================
// Function Name: get_unit_text
//   Description: Write an SI value in the unit of its text box with every digit it needs.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// Writes a value in the unit of its text box.
///
/// The text has at least three decimals and as many more as the value needs, so the box shows
/// exactly the value the program keeps. `to_si` is the size of the unit in SI, and 1 for a number
/// without a unit. A calculated value reads better with [`get_rounded_text`].
pub fn get_unit_text(value_si: f64, to_si: f64) -> String {
    get_exact_text(value_si, |value| value * to_si, |value| value / to_si)
}

//==================================================================================================
// Function Name: get_rounded_text
//   Description: Write a calculated SI value in a unit with three decimals.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// Writes a calculated value in a unit with three decimals, for a text the user cannot change.
///
/// `to_si` is the size of the unit in SI.
pub fn get_rounded_text(value_si: f64, to_si: f64) -> String {
    format!("{:.DECIMALS$}", value_si / to_si)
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
/// The text has at least three decimals and as many more as the value needs, so the box shows
/// exactly the value the program keeps.
pub fn validate_si_float(
    text: &str,
    previous_si_value: f64,
    to_si: impl Fn(f64) -> f64,
    to_unit: impl Fn(f64) -> f64,
    is_valid: impl Fn(f64) -> bool,
) -> (f64, String) {
    // Keep the Stored Value for a Text Which Is Unchanged or Not Valid=============================
    let typed = text.trim();
    let shown = get_exact_text(previous_si_value, &to_si, &to_unit);
    match typed.parse::<f64>() {
        Ok(parsed) if typed != shown && is_valid(to_si(parsed)) => {
            let value = to_si(parsed);
            (value, get_exact_text(value, to_si, to_unit))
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

//==================================================================================================
// Function Name: confirm_text
//   Description: Get the task which confirms the text of the box with the cursor.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
/// Confirms the number the user is still typing, as Enter does.
///
/// Return it before saving or running from a menu or a shortcut, where the user may never leave
/// the box: `confirm_text().chain(Task::done(Message::Save))`. It does nothing without a changed
/// text. The window has to come from [`get_frame`](crate::page::get_frame) or
/// [`get_dialog_layers`](crate::dialog::get_dialog_layers), and `Message` is the type of its
/// messages there.
pub fn confirm_text<Message: Clone + Send + 'static>() -> Task<Message> {
    operate(Confirm { messages: None }).then(|messages: Vec<Message>| {
        messages.into_iter().fold(Task::none(), |task, message| {
            task.chain(Task::done(message))
        })
    })
}
