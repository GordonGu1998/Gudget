//==================================================================================================
// Import
//==================================================================================================
// Import the Display Trait=========================================================================
use std::fmt::{self, Display};

// Import Components from the Iced Library==========================================================
use iced::widget::{Column, Row, Space, button, column, container, row, text};
use iced::{Alignment, Element, Length};

// Import Icons from the Lucide Icons Library=======================================================
use lucide_icons::Icon;

// Import the Typefaces=============================================================================
use crate::fonts;

// Import the Shared Sizes==========================================================================
use crate::sizes::{FORM_GAP, FORM_ROW_HEIGHT, FORM_TEXT_PADDING, FORM_TEXT_SIZE};

// Import the Card Floating above the Page==========================================================
use crate::popover::{Closing, Popover};

// Import the Styles of the Controls from the Style Module==========================================
use crate::style::{
    get_day_style, get_field_button_style, get_menu_style, get_nav_button_style,
    get_quiet_text_style,
};

//==================================================================================================
// Constants
//==================================================================================================
// Define the First and the Last Year of the Calendar===============================================
const YEAR_RANGE: (i32, i32) = (1, 9999);

// Define the Names of the Months and of the Days from Sunday On====================================
const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const WEEKDAYS: [&str; 7] = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"];

// Define the Days of the Calendar from the First of March of Year Zero to the First of 1970========
const DAYS_TO_1970: i64 = 719_468;

// Define the Days in Four Centuries and in Common Spans of Years===================================
const DAYS_IN_ERA: i64 = 146_097;
const YEARS_IN_ERA: i64 = 400;

// Define the Months in a Year and the Rows of Weeks Every Month Fits In============================
const MONTHS_IN_YEAR: i32 = 12;
const NUM_WEEK: usize = 6;

// Define the Size of a Day and of the Text in It===================================================
const DAY_WIDTH: f32 = 36.0;
const DAY_HEIGHT: f32 = 30.0;
const DAY_TEXT_SIZE: f32 = 15.0;

// Define the Padding and the Gap between the Parts of the Calendar=================================
const CALENDAR_PADDING: f32 = 12.0;
const CALENDAR_GAP: f32 = 8.0;

// Define the Width of the Box Which Opens the Calendar=============================================
const DATE_BOX_WIDTH: f32 = FORM_TEXT_SIZE * 10.0;

//==================================================================================================
// State
//==================================================================================================
// Declare a Day of the Calendar in Use Today=======================================================
/// A day of the calendar, from the year 1 to the year 9999.
///
/// It is written as `2026-12-30`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    // Define the Year==============================================================================
    year: i32,

    // Define the Month from 1 to 12================================================================
    month: u8,

    // Define the Day from 1========================================================================
    day: u8,
}

// Declare a Box with a Date and the Calendar It Opens==============================================
/// A box with a date, which opens a calendar.
///
/// Keep it in the state of the program, show it with [`get_view`](Self::get_view) and pass every
/// event to [`update`](Self::update).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatePicker {
    // Define the Chosen Date and the Outlined Day of Today=========================================
    date: Option<Date>,

    // Define the Day the Calendar Marks as Today===================================================
    today: Date,

    // Define the First Day of the Month Shown======================================================
    month: Date,

    // Define Whether a Week Starts on Monday Instead of Sunday=====================================
    starts_on_monday: bool,
}

//==================================================================================================
// Messages
//==================================================================================================
// Declare the Events of a Date Picker==============================================================
/// What the user did in the calendar of a [`DatePicker`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateEvent {
    // Define the Number of Months to Go On or Back=================================================
    /// The number of months to go on, or back when it is negative.
    MonthsMoved(i32),

    // Define the Day Chosen========================================================================
    /// The day the user chose.
    DateChosen(Date),
}

//==================================================================================================
// Implementation
//==================================================================================================
impl Date {
    //==============================================================================================
    // Function Name: new
    //   Description: Get a date or nothing for a day that does not exist.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    /// The date, or `None` for a day that does not exist.
    pub fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        let exists = (YEAR_RANGE.0..=YEAR_RANGE.1).contains(&year)
            && (1..=12).contains(&month)
            && (1..=get_month_length(year, month)).contains(&day);
        exists.then_some(Self { year, month, day })
    }

    //==============================================================================================
    // Function Name: from_unix_days
    //   Description: Get the date a number of days after the first day of 1970.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    /// The date a number of days after January 1, 1970.
    ///
    /// It stays within the years 1 to 9999.
    pub fn from_unix_days(days: i64) -> Self {
        // Stay between the First and the Last Day of the Calendar==================================
        let first = Self {
            year: YEAR_RANGE.0,
            month: 1,
            day: 1,
        };
        let last = Self {
            year: YEAR_RANGE.1,
            month: 12,
            day: 31,
        };
        let days = days.clamp(first.to_unix_days(), last.to_unix_days()) + DAYS_TO_1970;

        // Count the Years from March So a Leap Day Ends a Year=====================================
        let era = days.div_euclid(DAYS_IN_ERA);
        let day_of_era = days.rem_euclid(DAYS_IN_ERA);
        let year_of_era =
            (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let shifted = (5 * day_of_year + 2) / 153;
        let month = if shifted < 10 {
            shifted + 3
        } else {
            shifted - 9
        };
        Self {
            year: (year_of_era + era * YEARS_IN_ERA + i64::from(month <= 2)) as i32,
            month: month as u8,
            day: (day_of_year - (153 * shifted + 2) / 5 + 1) as u8,
        }
    }

    //==============================================================================================
    // Function Name: to_unix_days
    //   Description: Count the days from the first day of 1970 to the date.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    /// The number of days from January 1, 1970, negative before it.
    pub fn to_unix_days(self) -> i64 {
        let (month, day) = (i64::from(self.month), i64::from(self.day));
        let year = i64::from(self.year) - i64::from(month <= 2);
        let era = year.div_euclid(YEARS_IN_ERA);
        let year_of_era = year.rem_euclid(YEARS_IN_ERA);
        let shifted = if month > 2 { month - 3 } else { month + 9 };
        let day_of_year = (153 * shifted + 2) / 5 + day - 1;
        let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
        era * DAYS_IN_ERA + day_of_era - DAYS_TO_1970
    }

    //==============================================================================================
    // Function Name: year
    //   Description: Get the year.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    /// The year.
    pub fn year(self) -> i32 {
        self.year
    }

    //==============================================================================================
    // Function Name: month
    //   Description: Get the month from one to twelve.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    /// The month, from 1 to 12.
    pub fn month(self) -> u8 {
        self.month
    }

    //==============================================================================================
    // Function Name: day
    //   Description: Get the day of the month from one on.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    /// The day of the month, from 1.
    pub fn day(self) -> u8 {
        self.day
    }

    //==============================================================================================
    // Function Name: get_weekday
    //   Description: Get the day of the week from zero for Sunday to six for Saturday.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    /// The day of the week, from 0 for Sunday to 6 for Saturday.
    pub fn get_weekday(self) -> usize {
        (self.to_unix_days() + 4).rem_euclid(7) as usize
    }

    //==============================================================================================
    // Function Name: get_month_start
    //   Description: Get the first day of the month a number of months away.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn get_month_start(self, months: i32) -> Self {
        let first = YEAR_RANGE.0 * MONTHS_IN_YEAR;
        let last = YEAR_RANGE.1 * MONTHS_IN_YEAR + MONTHS_IN_YEAR - 1;
        let now = self.year * MONTHS_IN_YEAR + i32::from(self.month) - 1;
        let count = now.saturating_add(months).clamp(first, last);
        Self {
            year: count / MONTHS_IN_YEAR,
            month: (count % MONTHS_IN_YEAR) as u8 + 1,
            day: 1,
        }
    }

    //==============================================================================================
    // Function Name: get_month_name
    //   Description: Get the name of the month.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn get_month_name(self) -> &'static str {
        MONTHS
            .get(usize::from(self.month) - 1)
            .copied()
            .unwrap_or_default()
    }
}

impl Display for Date {
    //==============================================================================================
    // Function Name: fmt
    //   Description: Write the year the month and the day as numbers in the international order.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{:04}-{:02}-{:02}",
            self.year, self.month, self.day
        )
    }
}

impl DatePicker {
    //==============================================================================================
    // New Structure
    //==============================================================================================
    /// A picker with a chosen date, or none yet. The calendar outlines `today`.
    pub fn new(date: Option<Date>, today: Date) -> Self {
        Self {
            date,
            today,
            month: date.unwrap_or(today).get_month_start(0),
            starts_on_monday: false,
        }
    }

    //==============================================================================================
    // Function Name: starting_on_monday
    //   Description: Let every week start on Monday.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    /// Starts every week on Monday instead of Sunday.
    pub fn starting_on_monday(self) -> Self {
        Self {
            starts_on_monday: true,
            ..self
        }
    }

    //==============================================================================================
    // Function Name: get_date
    //   Description: Get the chosen date.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    /// The chosen date, if there is one.
    pub fn get_date(&self) -> Option<Date> {
        self.date
    }

    //==============================================================================================
    // Function Name: update
    //   Description: Turn to another month or take the chosen day.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    /// Turns to another month or takes the chosen day.
    pub fn update(&mut self, event: DateEvent) {
        match event {
            DateEvent::MonthsMoved(months) => self.month = self.month.get_month_start(months),
            DateEvent::DateChosen(date) => {
                self.date = Some(date);
                self.month = date.get_month_start(0);
            }
        }
    }

    //==============================================================================================
    // Function Name: get_view
    //   Description: Generate the box with the date which opens the calendar below it.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    /// The box with the date. A click opens the calendar, and choosing a day closes it.
    pub fn get_view<'a, Message: 'a>(
        &self,
        on_event: impl Fn(DateEvent) -> Message + 'a,
    ) -> Element<'a, Message> {
        // Write the Date or Ask for One============================================================
        let label = self.date.map_or_else(
            || {
                text("Choose a Date")
                    .size(FORM_TEXT_SIZE)
                    .style(get_quiet_text_style)
            },
            |date| {
                let month = date.get_month_name().get(..3).unwrap_or_default();
                text(format!("{month} {}, {}", date.day, date.year)).size(FORM_TEXT_SIZE)
            },
        );
        let icon = text(Icon::Calendar.unicode())
            .font(fonts::ICON)
            .size(FORM_TEXT_SIZE)
            .style(get_quiet_text_style);
        let trigger = row![label, Space::new().width(Length::Fill), icon]
            .width(Length::Fixed(DATE_BOX_WIDTH))
            .height(Length::Fixed(FORM_ROW_HEIGHT))
            .padding([0.0, 2.0 * FORM_TEXT_PADDING])
            .align_y(Alignment::Center);

        // Close the Calendar When a Day Is Chosen==================================================
        let popover = Popover::new(
            trigger.into(),
            self.get_calendar(),
            get_field_button_style,
            Closing::Picker(|event| matches!(event, DateEvent::DateChosen(_))),
        );
        Element::new(popover).map(on_event)
    }

    //==============================================================================================
    // Function Name: get_calendar
    //   Description: Generate the days of the month under the buttons turning to another one.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn get_calendar(&self) -> Element<'static, DateEvent> {
        // Define the Name of the Month between Four Arrows=========================================
        let arrow = |icon: Icon, months: i32| {
            let has_more = self.month.get_month_start(months) != self.month;
            button(
                text(icon.unicode())
                    .font(fonts::ICON)
                    .size(FORM_TEXT_SIZE)
                    .center(),
            )
            .on_press_maybe(has_more.then_some(DateEvent::MonthsMoved(months)))
            .padding(0)
            .width(Length::Fixed(DAY_HEIGHT))
            .height(Length::Fixed(DAY_HEIGHT))
            .style(get_nav_button_style(false))
        };
        let title = format!("{} {}", self.month.get_month_name(), self.month.year);
        let header = row![
            arrow(Icon::ChevronsLeft, -MONTHS_IN_YEAR),
            arrow(Icon::ChevronLeft, -1),
            text(title)
                .size(DAY_TEXT_SIZE)
                .font(fonts::BOLD)
                .width(Length::Fill)
                .align_x(Alignment::Center),
            arrow(Icon::ChevronRight, 1),
            arrow(Icon::ChevronsRight, MONTHS_IN_YEAR),
        ]
        .align_y(Alignment::Center);

        // Name the Days of the Week================================================================
        let shift = usize::from(self.starts_on_monday);
        let names = WEEKDAYS.iter().cycle().skip(shift).take(WEEKDAYS.len());
        let names = Row::with_children(names.map(|name| {
            container(
                text(*name)
                    .size(DAY_TEXT_SIZE - 2.0)
                    .style(get_quiet_text_style),
            )
            .center_x(Length::Fixed(DAY_WIDTH))
            .into()
        }));

        // Place the Days in Rows of Weeks Whose Number Never Changes===============================
        let empty = (self.month.get_weekday() + WEEKDAYS.len() - shift) % WEEKDAYS.len();
        let weeks = Column::with_children((0..NUM_WEEK).map(|week| {
            let days = (0..WEEKDAYS.len()).map(|column| {
                let day = (week * WEEKDAYS.len() + column + 1).checked_sub(empty);
                let date = day
                    .and_then(|day| u8::try_from(day).ok())
                    .and_then(|day| Date::new(self.month.year, self.month.month, day));
                self.get_day(date)
            });
            Row::with_children(days).into()
        }));

        // Return the Calendar with the Way Back to Today===========================================
        let today = button(text("Today").size(DAY_TEXT_SIZE).center())
            .on_press(DateEvent::DateChosen(self.today))
            .padding([FORM_TEXT_PADDING, FORM_GAP])
            .width(Length::Fill)
            .style(get_nav_button_style(false));
        container(
            column![header, names, weeks, today]
                .spacing(CALENDAR_GAP)
                .width(Length::Fixed(DAY_WIDTH * WEEKDAYS.len() as f32)),
        )
        .padding(CALENDAR_PADDING)
        .style(get_menu_style)
        .into()
    }

    //==============================================================================================
    // Function Name: get_day
    //   Description: Generate the button of a day or an empty place outside the month.
    //     Edit Date: Dec 30th, 2026.
    //==============================================================================================
    fn get_day(&self, date: Option<Date>) -> Element<'static, DateEvent> {
        let Some(date) = date else {
            return Space::new().width(DAY_WIDTH).height(DAY_HEIGHT).into();
        };
        button(text(date.day.to_string()).size(DAY_TEXT_SIZE).center())
            .on_press(DateEvent::DateChosen(date))
            .padding(0)
            .width(Length::Fixed(DAY_WIDTH))
            .height(Length::Fixed(DAY_HEIGHT))
            .style(get_day_style(self.date == Some(date), self.today == date))
            .into()
    }
}

//==================================================================================================
// Function Name: get_month_length
//   Description: Get the number of days of a month with the leap day.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn get_month_length(year: i32, month: u8) -> u8 {
    let is_leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    match month {
        4 | 6 | 9 | 11 => 30,
        2 if is_leap => 29,
        2 => 28,
        _ => 31,
    }
}
