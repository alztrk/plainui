//! Date/time value types and picker components: [`Calendar`],
//! [`DatePicker`], [`TimePicker`], and [`DateRangePicker`].
//!
//! The value types ([`PlainDate`], [`PlainTime`]) are dependency-free:
//! weekday and month arithmetic use Howard Hinnant's civil-date
//! algorithms (days-from-civil / civil-from-days) implemented by hand,
//! and "today" is derived from the system clock's epoch day count.
//! No chrono/time crates are used.
//!
//! The pickers follow the `Select` contract: the open state is
//! controlled (`open` + `on_open_change`), the value is controlled
//! (`value` + `on_change`), and the panel is an
//! [`AnchoredLayer`](crate::components::overlay_layer::AnchoredLayer)
//! below the trigger. Uncontrolled variants back the value with a
//! shared handle (`CalendarHandle`, `DatePickerHandle`,
//! `TimePickerHandle`, `DateRangeHandle`), mirroring
//! `SwitchHandle`/`RadioGroupHandle`.
//!
//! Keyboard (standalone [`Calendar`] with a focus handle): arrow keys
//! move the focused day by one day (left/right) or one week
//! (up/down), PageUp/PageDown move by month, Home/End jump to the
//! first/last day of the viewed month, and Enter/Space select.
//!
//! Semantic actions: each day cell is a single `GridCell` handler
//! node (`Invoke`/`Select`/`AddToSelection` run the same commit
//! handler as a click; disabled days return
//! `ActionError::Disabled`, `RemoveFromSelection` is unsupported —
//! see `render_calendar`). Each picker trigger is a single handler
//! node over the whole component (the `Select` pattern; routed
//! through `OverlayTriggerBehavior` — see `picker_semantic`).

use crate::accessibility::{AccessibilityConfig, AccessibilityInfo, SemanticRole};
use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{ControlSize, LineHeight, Radius, TextSize, Weight};
use gpui::{
    AnyElement, App, CursorStyle, Div, ElementId, FocusHandle, Hsla, InteractiveElement,
    IntoElement, KeyDownEvent, ParentElement, Stateful, StatefulInteractiveElement, Styled, Window,
    div,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

// ---------------------------------------------------------------------------
// Handler types
// ---------------------------------------------------------------------------

/// Handler receiving a newly selected date.
pub type DateSelectHandler = Rc<dyn Fn(PlainDate, &mut Window, &mut App) + 'static>;
/// Handler receiving a newly committed date from a picker.
pub type DateChangeHandler = Rc<dyn Fn(PlainDate, &mut Window, &mut App) + 'static>;
/// Handler receiving a newly committed time from a time picker.
pub type TimeChangeHandler = Rc<dyn Fn(PlainTime, &mut Window, &mut App) + 'static>;
/// Handler receiving a completed `(start, end)` date range.
pub type DateRangeChangeHandler =
    Rc<dyn Fn((PlainDate, PlainDate), &mut Window, &mut App) + 'static>;
/// Handler receiving the pending (first-click) range start, or `None`
/// when the pending start is cleared.
pub type PendingStartHandler = Rc<dyn Fn(Option<PlainDate>, &mut Window, &mut App) + 'static>;
/// Handler receiving the new open state of a picker popover.
pub type PickerOpenHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;
/// Handler notified when the viewed month changes (any date in the
/// new month is passed; consumers normalize with
/// [`PlainDate::first_of_month`]).
pub type DateMonthChangeHandler = Rc<dyn Fn(PlainDate, &mut Window, &mut App) + 'static>;
/// Handler notified when the keyboard-focused date changes.
pub type DateFocusChangeHandler = Rc<dyn Fn(PlainDate, &mut Window, &mut App) + 'static>;
/// Handler for the range picker's clear affordance.
pub type DateClearHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;
/// Predicate marking individual dates as disabled.
pub type DisabledDatePredicate = Rc<dyn Fn(PlainDate) -> bool + 'static>;

type StepHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

// ---------------------------------------------------------------------------
// Builders shared by every component in this module
// ---------------------------------------------------------------------------

macro_rules! common_builders {
    ($ty:ty) => {
        /// Theme for colours/tokens (defaults to the active theme).
        #[must_use]
        pub fn theme(mut self, theme: Theme) -> Self {
            self.theme = Some(theme);
            self
        }

        /// Reusable style overrides (merged over the component defaults).
        #[must_use]
        pub fn style(mut self, style: Style) -> Self {
            self.styles.style = self.styles.style.merge(style);
            self
        }

        /// Hover-state style overrides.
        #[must_use]
        pub fn hover_style(mut self, style: Style) -> Self {
            self.styles.hover = self.styles.hover.merge(style);
            self
        }

        /// Focus-state style overrides.
        #[must_use]
        pub fn focus_style(mut self, style: Style) -> Self {
            self.styles.focus = self.styles.focus.merge(style);
            self
        }

        /// Active/pressed-state style overrides.
        #[must_use]
        pub fn active_style(mut self, style: Style) -> Self {
            self.styles.active = self.styles.active.merge(style);
            self
        }

        /// Disabled-state style built by a closure over an empty [`Style`].
        #[must_use]
        pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> Self {
            self.styles.disabled = build(Style::new());
            self
        }

        /// Custom visual variant style (merged under `.style(..)` overrides).
        #[must_use]
        pub fn custom_variant(mut self, style: Style) -> Self {
            self.styles.style = style.merge(self.styles.style);
            self
        }

        /// Accessibility semantics (role/name/state + tree registration).
        #[must_use]
        pub fn accessibility(mut self, config: AccessibilityConfig) -> Self {
            self.accessibility.merge_config(&config);
            self
        }

        /// Accessible name (independent of visible text).
        #[must_use]
        pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Self {
            self.accessibility.name = Some(label.into());
            self
        }

        /// Accessible description.
        #[must_use]
        pub fn accessible_description(
            mut self,
            description: impl Into<gpui::SharedString>,
        ) -> Self {
            self.accessibility.description = Some(description.into());
            self
        }

        /// Focus-visible indicator style (keyboard focus only).
        #[must_use]
        pub fn focus_visible(mut self, build: impl FnOnce(Style) -> Style) -> Self {
            self.accessibility.focus_visible_style = Some(build(Style::new()));
            self
        }
    };
}

// ---------------------------------------------------------------------------
// Weekday
// ---------------------------------------------------------------------------

/// Day of the week. Monday-first indexing (`Monday.index() == 0`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Weekday {
    /// Monday.
    #[default]
    Monday,
    /// Tuesday.
    Tuesday,
    /// Wednesday.
    Wednesday,
    /// Thursday.
    Thursday,
    /// Friday.
    Friday,
    /// Saturday.
    Saturday,
    /// Sunday.
    Sunday,
}

impl Weekday {
    /// All weekdays, Monday first.
    pub const ALL: [Weekday; 7] = [
        Weekday::Monday,
        Weekday::Tuesday,
        Weekday::Wednesday,
        Weekday::Thursday,
        Weekday::Friday,
        Weekday::Saturday,
        Weekday::Sunday,
    ];

    /// Monday-first index (`0..=6`).
    #[must_use]
    pub const fn index(self) -> u32 {
        match self {
            Weekday::Monday => 0,
            Weekday::Tuesday => 1,
            Weekday::Wednesday => 2,
            Weekday::Thursday => 3,
            Weekday::Friday => 4,
            Weekday::Saturday => 5,
            Weekday::Sunday => 6,
        }
    }

    /// Weekday for a Monday-first index (wraps modulo 7).
    #[must_use]
    pub const fn from_index(index: u32) -> Weekday {
        match index % 7 {
            0 => Weekday::Monday,
            1 => Weekday::Tuesday,
            2 => Weekday::Wednesday,
            3 => Weekday::Thursday,
            4 => Weekday::Friday,
            5 => Weekday::Saturday,
            _ => Weekday::Sunday,
        }
    }

    /// Full English name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Weekday::Monday => "Monday",
            Weekday::Tuesday => "Tuesday",
            Weekday::Wednesday => "Wednesday",
            Weekday::Thursday => "Thursday",
            Weekday::Friday => "Friday",
            Weekday::Saturday => "Saturday",
            Weekday::Sunday => "Sunday",
        }
    }

    /// Short English name (`Mon`..`Sun`).
    #[must_use]
    pub const fn short_name(self) -> &'static str {
        match self {
            Weekday::Monday => "Mon",
            Weekday::Tuesday => "Tue",
            Weekday::Wednesday => "Wed",
            Weekday::Thursday => "Thu",
            Weekday::Friday => "Fri",
            Weekday::Saturday => "Sat",
            Weekday::Sunday => "Sun",
        }
    }
}

// ---------------------------------------------------------------------------
// PlainDate
// ---------------------------------------------------------------------------

const MONTH_NAMES: [&str; 12] = [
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

/// Whether `year` is a leap year in the proleptic Gregorian calendar
/// (divisible by 4, except centuries not divisible by 400).
#[must_use]
pub const fn is_leap_year(year: i32) -> bool {
    (year.rem_euclid(4) == 0 && year.rem_euclid(100) != 0) || year.rem_euclid(400) == 0
}

/// Days in `month` (1..=12) of `year`; out-of-range months are
/// clamped into `1..=12`.
#[must_use]
pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month.clamp(1, 12) {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
    }
}

/// Days from civil date (Hinnant's `days_from_civil`): days since
/// 1970-01-01 for the proleptic Gregorian date `(year, month, day)`.
const fn days_from_civil(year: i32, month: u32, day: u32) -> i64 {
    let y = year as i64 - if month <= 2 { 1 } else { 0 };
    let era = y.div_euclid(400);
    let yoe = y - era * 400; // [0, 399]
    let mp = (month as i64 + 9) % 12; // Mar = 0 .. Feb = 11
    let doy = (153 * mp + 2) / 5 + day as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Inverse of [`days_from_civil`] (Hinnant's `civil_from_days`).
fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097; // [0, 146096]
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let day = u32::try_from(doy - (153 * mp + 2) / 5 + 1).unwrap_or(1); // [1, 31]
    let month = u32::try_from(if mp < 10 { mp + 3 } else { mp - 9 }).unwrap_or(1); // [1, 12]
    let year = if month <= 2 { y + 1 } else { y };
    #[allow(clippy::cast_possible_truncation)] // supported dates keep the year inside i32
    let year_i32 = year as i32;
    (year_i32, month, day)
}

/// A calendar date (proleptic Gregorian). Fields are public; use
/// [`PlainDate::new`] for validation or [`PlainDate::clamped`] to
/// clamp out-of-range components into a valid date.
///
/// ```rust
/// use plainui::prelude::*;
/// let leap_day = PlainDate::new(2024, 2, 29).unwrap();
/// assert_eq!(leap_day.add_days(1), PlainDate::new(2024, 3, 1).unwrap());
/// assert!(PlainDate::new(2023, 2, 29).is_none());
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlainDate {
    /// Full year (e.g. 2026).
    pub year: i32,
    /// Month, `1..=12`.
    pub month: u32,
    /// Day of month, `1..=31`.
    pub day: u32,
}

impl PlainDate {
    /// Validated constructor: `year` in `1..=9999`, `month` in
    /// `1..=12`, `day` within the month (leap-aware).
    #[must_use]
    pub fn new(year: i32, month: u32, day: u32) -> Option<PlainDate> {
        if !(1..=9999).contains(&year) || !(1..=12).contains(&month) {
            return None;
        }
        if day == 0 || day > days_in_month(year, month) {
            return None;
        }
        Some(PlainDate { year, month, day })
    }

    /// Clamping constructor: each component is clamped into its
    /// valid range (year `1..=9999`, month `1..=12`, day
    /// `1..=days_in_month`).
    #[must_use]
    pub fn clamped(year: i32, month: u32, day: u32) -> PlainDate {
        let year = year.clamp(1, 9999);
        let month = month.clamp(1, 12);
        let day = day.clamp(1, days_in_month(year, month));
        PlainDate { year, month, day }
    }

    /// Today's date from the system clock (epoch-day count).
    #[must_use]
    pub fn today() -> PlainDate {
        let days = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| {
                i64::try_from(d.as_secs() / 86_400).unwrap_or(i64::MAX)
            });
        PlainDate::from_epoch_days(days)
    }

    /// Date `days` days after 1970-01-01 (negative = before).
    #[must_use]
    pub fn from_epoch_days(days: i64) -> PlainDate {
        let (year, month, day) = civil_from_days(days);
        PlainDate { year, month, day }
    }

    /// Days since 1970-01-01.
    #[must_use]
    pub const fn to_epoch_days(self) -> i64 {
        days_from_civil(self.year, self.month, self.day)
    }

    /// Parse `yyyy-MM-dd` (single-digit month/day also accepted).
    #[must_use]
    pub fn parse_iso(text: &str) -> Option<PlainDate> {
        let mut parts = text.trim().split('-');
        let year: i32 = parts.next()?.parse().ok()?;
        let month: u32 = parts.next()?.parse().ok()?;
        let day: u32 = parts.next()?.parse().ok()?;
        if parts.next().is_some() {
            return None;
        }
        PlainDate::new(year, month, day)
    }

    /// Whether this date's year is a leap year.
    #[must_use]
    pub const fn is_leap_year(self) -> bool {
        is_leap_year(self.year)
    }

    /// Days in this date's month.
    #[must_use]
    pub fn days_in_month(self) -> u32 {
        days_in_month(self.year, self.month)
    }

    /// Weekday of this date (days-from-civil; 1970-01-01 was a
    /// Thursday).
    #[must_use]
    pub fn weekday(self) -> Weekday {
        let index = (self.to_epoch_days().rem_euclid(7) + 3) % 7;
        Weekday::from_index(u32::try_from(index).unwrap_or_default()) // index in [0, 6]
    }

    /// This date shifted by `days` (negative = backwards), crossing
    /// month/year boundaries.
    #[must_use]
    pub fn add_days(self, days: i64) -> PlainDate {
        PlainDate::from_epoch_days(self.to_epoch_days() + days)
    }

    /// This date shifted by `months` (negative = backwards); the day
    /// is clamped to the target month's length (Jan 31 + 1 month =
    /// Feb 28/29).
    #[must_use]
    pub fn add_months(self, months: i32) -> PlainDate {
        let total = i64::from(self.year) * 12 + i64::from(self.month - 1) + i64::from(months);
        #[allow(clippy::cast_possible_truncation)]
        // validated years + i32 month shift stay inside i32
        let year = total.div_euclid(12) as i32;
        let month = u32::try_from(total.rem_euclid(12) + 1).unwrap_or(1); // [1, 12]
        let day = self.day.min(days_in_month(year, month));
        PlainDate { year, month, day }
    }

    /// This date shifted by `years` (leap-aware day clamping, like
    /// [`PlainDate::add_months`]).
    #[must_use]
    pub fn add_years(self, years: i32) -> PlainDate {
        self.add_months(years.saturating_mul(12))
    }

    /// First day of this date's month.
    #[must_use]
    pub const fn first_of_month(self) -> PlainDate {
        PlainDate {
            year: self.year,
            month: self.month,
            day: 1,
        }
    }

    /// Last day of this date's month.
    #[must_use]
    pub fn last_of_month(self) -> PlainDate {
        PlainDate {
            year: self.year,
            month: self.month,
            day: self.days_in_month(),
        }
    }

    /// Signed day count from this date to `other` (positive when
    /// `other` is later).
    #[must_use]
    pub fn days_until(self, other: PlainDate) -> i64 {
        other.to_epoch_days() - self.to_epoch_days()
    }

    /// Whether this date is within `min..=max` (either bound may be
    /// `None` for unbounded).
    #[must_use]
    pub fn is_between(self, min: Option<PlainDate>, max: Option<PlainDate>) -> bool {
        min.is_none_or(|lo| self >= lo) && max.is_none_or(|hi| self <= hi)
    }

    /// Clamp this date into `min..=max` (either bound may be `None`).
    #[must_use]
    pub fn clamp_to(self, min: Option<PlainDate>, max: Option<PlainDate>) -> PlainDate {
        let mut date = self;
        if let Some(lo) = min
            && date < lo
        {
            date = lo;
        }
        if let Some(hi) = max
            && date > hi
        {
            date = hi;
        }
        date
    }

    /// Full English month name (`January`..`December`).
    #[must_use]
    pub fn month_name(self) -> &'static str {
        MONTH_NAMES[(self.month.clamp(1, 12) - 1) as usize]
    }

    /// `yyyy-MM-dd` formatting.
    #[must_use]
    pub fn format_iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    /// `"<Month> <year>"` heading for a month grid (e.g. `February 2026`).
    #[must_use]
    pub fn format_month_year(self) -> String {
        format!("{} {}", self.month_name(), self.year)
    }
}

impl std::fmt::Display for PlainDate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.format_iso())
    }
}

// ---------------------------------------------------------------------------
// PlainTime
// ---------------------------------------------------------------------------

/// A wall-clock time of day (no date, no time zone).
///
/// ```rust
/// use plainui::prelude::*;
/// let t = PlainTime::clamped(25, 61, 90);
/// assert_eq!(t, PlainTime::new(23, 59, 59).unwrap());
/// assert_eq!(PlainTime::new(9, 5, 0).unwrap().format_hh_mm(), "09:05");
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlainTime {
    /// Hour, `0..=23`.
    pub hour: u32,
    /// Minute, `0..=59`.
    pub minute: u32,
    /// Second, `0..=59`.
    pub second: u32,
}

impl PlainTime {
    /// Midnight (`00:00:00`).
    pub const MIDNIGHT: PlainTime = PlainTime {
        hour: 0,
        minute: 0,
        second: 0,
    };

    /// Last second of the day (`23:59:59`).
    pub const END_OF_DAY: PlainTime = PlainTime {
        hour: 23,
        minute: 59,
        second: 59,
    };

    /// Validated constructor (`hour <= 23`, `minute/second <= 59`).
    #[must_use]
    pub const fn new(hour: u32, minute: u32, second: u32) -> Option<PlainTime> {
        if hour > 23 || minute > 59 || second > 59 {
            return None;
        }
        Some(PlainTime {
            hour,
            minute,
            second,
        })
    }

    /// Clamping constructor: each field is clamped to its maximum.
    #[must_use]
    pub const fn clamped(hour: u32, minute: u32, second: u32) -> PlainTime {
        PlainTime {
            hour: if hour > 23 { 23 } else { hour },
            minute: if minute > 59 { 59 } else { minute },
            second: if second > 59 { 59 } else { second },
        }
    }

    /// Parse `HH:MM` or `HH:MM:SS` (single-digit fields accepted).
    #[must_use]
    pub fn parse(text: &str) -> Option<PlainTime> {
        let mut parts = text.trim().split(':');
        let hour: u32 = parts.next()?.parse().ok()?;
        let minute: u32 = parts.next()?.parse().ok()?;
        let second: u32 = parts.next().map_or(Some(0), |s| s.parse().ok())?;
        if parts.next().is_some() {
            return None;
        }
        PlainTime::new(hour, minute, second)
    }

    /// Seconds since midnight.
    #[must_use]
    pub const fn to_seconds(self) -> u32 {
        self.hour * 3600 + self.minute * 60 + self.second
    }

    /// Time `total_seconds` after midnight, wrapping modulo one day.
    #[must_use]
    pub fn from_seconds_wrapping(total_seconds: u32) -> PlainTime {
        let total = total_seconds % 86_400;
        PlainTime {
            hour: total / 3600,
            minute: (total % 3600) / 60,
            second: total % 60,
        }
    }

    /// This time shifted by `seconds` (negative = backwards),
    /// wrapping around midnight.
    #[must_use]
    pub fn add_seconds(self, seconds: i64) -> PlainTime {
        let total = (i64::from(self.to_seconds()) + seconds).rem_euclid(86_400);
        PlainTime::from_seconds_wrapping(u32::try_from(total).unwrap_or_default()) // total in [0, 86_400)
    }

    /// This time shifted by `minutes`, wrapping around midnight.
    #[must_use]
    pub fn add_minutes(self, minutes: i64) -> PlainTime {
        self.add_seconds(minutes.saturating_mul(60))
    }

    /// `HH:MM` formatting.
    #[must_use]
    pub fn format_hh_mm(self) -> String {
        format!("{:02}:{:02}", self.hour, self.minute)
    }

    /// `HH:MM:SS` formatting.
    #[must_use]
    pub fn format_hms(self) -> String {
        format!("{:02}:{:02}:{:02}", self.hour, self.minute, self.second)
    }
}

impl std::fmt::Display for PlainTime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.format_hms())
    }
}

// ---------------------------------------------------------------------------
// Shared calendar state behind the uncontrolled handles
// ---------------------------------------------------------------------------

/// Mutable state shared by the calendar-backed handles: the selected
/// value plus the viewed month and keyboard-focused date (so month
/// navigation also works without a controlled parent).
#[derive(Clone, Debug)]
pub struct CalShared {
    value: Option<PlainDate>,
    month: PlainDate,
    focused: PlainDate,
    view: CalendarView,
}

impl CalShared {
    fn new(value: Option<PlainDate>) -> CalShared {
        let anchor = value.unwrap_or_else(PlainDate::today);
        CalShared {
            value,
            month: anchor.first_of_month(),
            focused: anchor,
            view: CalendarView::Day,
        }
    }

    fn set_value(&mut self, value: Option<PlainDate>) {
        self.view = CalendarView::Day;
        self.value = value;
        if let Some(date) = value {
            self.month = date.first_of_month();
            self.focused = date;
        }
    }
}

/// Shared uncontrolled state for [`Calendar::uncontrolled`].
#[derive(Clone, Debug)]
pub struct CalendarHandle(pub Rc<RefCell<CalShared>>);

impl CalendarHandle {
    /// New handle holding `value` (viewed month/focus follow it, or
    /// today when `None`).
    #[must_use]
    pub fn new(value: Option<PlainDate>) -> CalendarHandle {
        CalendarHandle(Rc::new(RefCell::new(CalShared::new(value))))
    }

    /// Current selected date.
    #[must_use]
    pub fn get(&self) -> Option<PlainDate> {
        self.0.borrow().value
    }

    /// Set the selected date (viewed month/focus follow it).
    pub fn set(&self, value: Option<PlainDate>) {
        self.0.borrow_mut().set_value(value);
    }
}

/// Shared uncontrolled state for [`DatePicker::uncontrolled`].
#[derive(Clone, Debug)]
pub struct DatePickerHandle(pub Rc<RefCell<CalShared>>);

impl DatePickerHandle {
    /// New handle holding `value` (viewed month/focus follow it, or
    /// today when `None`).
    #[must_use]
    pub fn new(value: Option<PlainDate>) -> DatePickerHandle {
        DatePickerHandle(Rc::new(RefCell::new(CalShared::new(value))))
    }

    /// Current selected date.
    #[must_use]
    pub fn get(&self) -> Option<PlainDate> {
        self.0.borrow().value
    }

    /// Set the selected date (viewed month/focus follow it).
    pub fn set(&self, value: Option<PlainDate>) {
        self.0.borrow_mut().set_value(value);
    }
}

/// Shared uncontrolled state for [`TimePicker::uncontrolled`].
#[derive(Clone, Debug)]
pub struct TimePickerHandle(pub Rc<RefCell<Option<PlainTime>>>);

impl TimePickerHandle {
    /// New handle holding `value`.
    #[must_use]
    pub fn new(value: Option<PlainTime>) -> TimePickerHandle {
        TimePickerHandle(Rc::new(RefCell::new(value)))
    }

    /// Current time.
    #[must_use]
    pub fn get(&self) -> Option<PlainTime> {
        *self.0.borrow()
    }

    /// Set the time.
    pub fn set(&self, value: Option<PlainTime>) {
        *self.0.borrow_mut() = value;
    }
}

/// Mutable state behind [`DateRangeHandle`]: the completed range,
/// the pending first click, and the shared calendar navigation.
#[derive(Clone, Debug)]
pub struct RangeShared {
    value: Option<(PlainDate, PlainDate)>,
    pending_start: Option<PlainDate>,
    cal: CalShared,
}

/// Shared uncontrolled state for [`DateRangePicker::uncontrolled`].
#[derive(Clone, Debug)]
pub struct DateRangeHandle(pub Rc<RefCell<RangeShared>>);

impl DateRangeHandle {
    /// New handle holding `value` (viewed month/focus follow the
    /// start date, or today when `None`).
    #[must_use]
    pub fn new(value: Option<(PlainDate, PlainDate)>) -> DateRangeHandle {
        let start = value.map(|(start, _end)| start);
        DateRangeHandle(Rc::new(RefCell::new(RangeShared {
            value,
            pending_start: None,
            cal: CalShared::new(start),
        })))
    }

    /// Current completed range.
    #[must_use]
    pub fn get(&self) -> Option<(PlainDate, PlainDate)> {
        self.0.borrow().value
    }

    /// Set the completed range (clears any pending start).
    pub fn set(&self, value: Option<(PlainDate, PlainDate)>) {
        let mut state = self.0.borrow_mut();
        state.value = value;
        state.pending_start = None;
        state.cal.set_value(value.map(|(start, _end)| start));
    }

    /// Current pending (first-click) start date, if any.
    #[must_use]
    pub fn pending_start(&self) -> Option<PlainDate> {
        self.0.borrow().pending_start
    }

    /// Set or clear the pending start date.
    pub fn set_pending_start(&self, pending: Option<PlainDate>) {
        self.0.borrow_mut().pending_start = pending;
    }
}

// ---------------------------------------------------------------------------
// Calendar core rendering (shared by Calendar and the pickers)
// ---------------------------------------------------------------------------

/// Calendar drill-down view: day grid, month picker, or year
/// picker. Clicking the header cycles Day -> Month -> Year ->
/// Day; in Month view the arrows step years and in Year view
/// they step decades. Only single-calendar (`NavMode::Both`)
/// surfaces switch views.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CalendarView {
    /// Day cells of one month (default).
    #[default]
    Day,
    /// Twelve month cells of one year.
    Month,
    /// Twelve year cells around the current decade.
    Year,
}

impl CalendarView {
    /// Next drill level when the header is clicked.
    #[must_use]
    pub const fn next(self) -> CalendarView {
        match self {
            CalendarView::Day => CalendarView::Month,
            CalendarView::Month => CalendarView::Year,
            CalendarView::Year => CalendarView::Day,
        }
    }
}

/// View-change handler receiving the new [`CalendarView`].
pub type CalendarViewChangeHandler = Rc<dyn Fn(CalendarView, &mut Window, &mut App) + 'static>;

/// Shared view-mode state for controlled calendars/pickers
/// (uncontrolled handles carry the view in their shared state).
#[derive(Clone, Debug)]
pub struct CalendarViewHandle(pub Rc<Cell<CalendarView>>);

impl CalendarViewHandle {
    /// New handle in day view.
    #[must_use]
    pub fn new() -> CalendarViewHandle {
        CalendarViewHandle(Rc::new(Cell::new(CalendarView::Day)))
    }

    /// Current view.
    #[must_use]
    pub fn get(&self) -> CalendarView {
        self.0.get()
    }

    /// Set the view.
    pub fn set(&self, view: CalendarView) {
        self.0.set(view);
    }
}

impl Default for CalendarViewHandle {
    fn default() -> Self {
        Self::new()
    }
}

/// Which month-navigation buttons the header shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NavMode {
    /// Both previous and next.
    Both,
    /// Only previous (first of two side-by-side calendars).
    PrevOnly,
    /// Only next (second of two side-by-side calendars).
    NextOnly,
}

/// Owned parameters for one month grid (see `render_calendar`).
struct CalCore {
    id: ElementId,
    theme: Theme,
    month: PlainDate,
    selected: Option<PlainDate>,
    focused: PlainDate,
    today: PlainDate,
    min_date: Option<PlainDate>,
    max_date: Option<PlainDate>,
    disabled_pred: Option<DisabledDatePredicate>,
    first_weekday: Weekday,
    disabled: bool,
    range_start: Option<PlainDate>,
    range_end: Option<PlainDate>,
    nav: NavMode,
    focus_handle: Option<FocusHandle>,
    on_commit: Option<DateSelectHandler>,
    on_month_change: Option<DateMonthChangeHandler>,
    on_focus_change: Option<DateFocusChangeHandler>,
    view_mode: CalendarView,
    on_view_change: Option<CalendarViewChangeHandler>,
}

fn date_enabled(
    date: PlainDate,
    min: Option<PlainDate>,
    max: Option<PlainDate>,
    pred: Option<&DisabledDatePredicate>,
) -> bool {
    date.is_between(min, max) && !pred.is_some_and(|p| p(date))
}

/// Clamp `candidate` into bounds, then step by `dir_days` (bounded)
/// until an enabled date is reached; falls back to the clamped
/// candidate.
fn find_enabled(
    candidate: PlainDate,
    dir_days: i64,
    min: Option<PlainDate>,
    max: Option<PlainDate>,
    pred: Option<&DisabledDatePredicate>,
) -> PlainDate {
    let mut date = candidate.clamp_to(min, max);
    for _ in 0..372 {
        if date_enabled(date, min, max, pred) {
            return date;
        }
        date = date.add_days(dir_days);
        if dir_days > 0 && max.is_some_and(|hi| date > hi) {
            break;
        }
        if dir_days < 0 && min.is_some_and(|lo| date < lo) {
            break;
        }
    }
    candidate.clamp_to(min, max)
}

/// Render one month grid: navigation header, weekday row, and day
/// cells. The caller wraps it (standalone, or inside a popover panel).
#[allow(clippy::too_many_lines)]
fn render_calendar(core: CalCore) -> Stateful<Div> {
    let CalCore {
        id,
        theme,
        month,
        selected,
        focused,
        today,
        min_date,
        max_date,
        disabled_pred,
        first_weekday,
        disabled,
        range_start,
        range_end,
        nav,
        focus_handle,
        on_commit,
        on_month_change,
        on_focus_change,
        view_mode,
        on_view_change,
    } = core;
    let tokens = &theme.tokens;
    let colors = &theme.colors;
    let month = month.first_of_month();
    let cell = tokens.spacing(8.0);

    // Drill-down view (single calendars only): header arrows
    // step months in Day view, years in Month view, decades in
    // Year view.
    let view = if nav == NavMode::Both {
        view_mode
    } else {
        CalendarView::Day
    };
    let (prev_target_month, prev_target_focus, next_target_month, next_target_focus) = match view {
        CalendarView::Day => (
            month.add_months(-1),
            find_enabled(
                focused.add_months(-1),
                -1,
                min_date,
                max_date,
                disabled_pred.as_ref(),
            ),
            month.add_months(1),
            find_enabled(
                focused.add_months(1),
                1,
                min_date,
                max_date,
                disabled_pred.as_ref(),
            ),
        ),
        CalendarView::Month => (
            month.add_years(-1),
            find_enabled(
                focused.add_years(-1),
                -1,
                min_date,
                max_date,
                disabled_pred.as_ref(),
            ),
            month.add_years(1),
            find_enabled(
                focused.add_years(1),
                1,
                min_date,
                max_date,
                disabled_pred.as_ref(),
            ),
        ),
        CalendarView::Year => (
            month.add_years(-10),
            find_enabled(
                focused.add_years(-10),
                -1,
                min_date,
                max_date,
                disabled_pred.as_ref(),
            ),
            month.add_years(10),
            find_enabled(
                focused.add_years(10),
                1,
                min_date,
                max_date,
                disabled_pred.as_ref(),
            ),
        ),
    };
    let prev_disabled = disabled
        || min_date.is_some_and(|lo| prev_target_month.last_of_month() < lo)
        || on_month_change.is_none();
    let next_disabled = disabled
        || max_date.is_some_and(|hi| next_target_month.first_of_month() > hi)
        || on_month_change.is_none();

    let header = div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .child(match nav {
            NavMode::Both | NavMode::PrevOnly => {
                let handler = on_month_change.clone();
                let focus_handler = on_focus_change.clone();
                let target_month = prev_target_month;
                let target_focused = prev_target_focus;
                crate::components::button::Button::with_id((id.clone(), "prev"), "‹")
                    .theme(theme.clone())
                    .variant(crate::components::button::ButtonVariant::Ghost)
                    .size(crate::components::button::ButtonSize::Sm)
                    .disabled(prev_disabled)
                    .on_click(move |_event, window, cx| {
                        if let Some(h) = &handler {
                            h(target_month, window, cx);
                        }
                        if let Some(h) = &focus_handler {
                            h(target_focused, window, cx);
                        }
                    })
                    .into_any_element()
            }
            NavMode::NextOnly => div().w(cell).h(cell).into_any_element(),
        })
        .child({
            let decade_start = month.year - month.year.rem_euclid(10);
            let label = match view {
                CalendarView::Day => month.format_month_year(),
                CalendarView::Month => month.year.to_string(),
                CalendarView::Year => format!("{decade_start} \u{2013} {}", decade_start + 9),
            };
            let base = || {
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .typography_token(tokens, TextSize::Base, Weight::Normal, LineHeight::Snug)
                    .text_theme(
                        &theme,
                        if disabled {
                            SemanticColor::DisabledForeground
                        } else {
                            SemanticColor::Foreground
                        },
                    )
                    .child(label.clone())
            };
            if !disabled && let Some(handler) = &on_view_change {
                let handler = handler.clone();
                let next_view = view.next();
                let hover_bg = colors.get(SemanticColor::Muted);
                base()
                    .id((id.clone(), "view-switch"))
                    .px(tokens.spacing(2.0))
                    .py(tokens.spacing(0.5))
                    .rounded_token(tokens, Radius::Sm)
                    .cursor(gpui::CursorStyle::PointingHand)
                    .hover(move |style| style.bg(hover_bg))
                    .on_click(move |_event, window, cx| handler(next_view, window, cx))
                    .into_any_element()
            } else {
                base().into_any_element()
            }
        })
        .child(match nav {
            NavMode::Both | NavMode::NextOnly => {
                let handler = on_month_change.clone();
                let focus_handler = on_focus_change.clone();
                let target_month = next_target_month;
                let target_focused = next_target_focus;
                crate::components::button::Button::with_id((id.clone(), "next"), "›")
                    .theme(theme.clone())
                    .variant(crate::components::button::ButtonVariant::Ghost)
                    .size(crate::components::button::ButtonSize::Sm)
                    .disabled(next_disabled)
                    .on_click(move |_event, window, cx| {
                        if let Some(h) = &handler {
                            h(target_month, window, cx);
                        }
                        if let Some(h) = &focus_handler {
                            h(target_focused, window, cx);
                        }
                    })
                    .into_any_element()
            }
            NavMode::PrevOnly => div().w(cell).h(cell).into_any_element(),
        });

    let mut weekday_row = div().flex().flex_row();
    for offset in 0..7u32 {
        let weekday = Weekday::from_index(first_weekday.index() + offset);
        weekday_row = weekday_row.child(
            div()
                .w(cell)
                .h(cell)
                .flex()
                .items_center()
                .justify_center()
                .typography_token(tokens, TextSize::Sm, Weight::Normal, LineHeight::Snug)
                .text_theme(&theme, SemanticColor::MutedForeground)
                .child(weekday.short_name()),
        );
    }

    let lead = (month.weekday().index() + 7 - first_weekday.index()) % 7;
    let dim = month.days_in_month();
    let total_slots = (lead + dim).div_ceil(7) * 7;
    let mut grid = div().flex().flex_col();
    let mut day_row = div().flex().flex_row();
    for slot in 0..total_slots {
        if slot >= lead && slot < lead + dim {
            let day = slot - lead + 1;
            let date = PlainDate {
                year: month.year,
                month: month.month,
                day,
            };
            let is_selected = selected == Some(date);
            let is_endpoint = range_start == Some(date) || range_end == Some(date);
            let in_range = match (range_start, range_end) {
                (Some(start), Some(end)) => date > start && date < end,
                _ => false,
            };
            let is_today = date == today;
            let is_focused = date == focused && !disabled;
            let cell_disabled =
                disabled || !date_enabled(date, min_date, max_date, disabled_pred.as_ref());

            let (bg, fg, border) = if cell_disabled {
                (
                    Hsla {
                        a: 0.0,
                        ..colors.primary
                    },
                    colors.get(SemanticColor::DisabledForeground),
                    Hsla {
                        a: 0.0,
                        ..colors.focus_ring
                    },
                )
            } else if is_selected || is_endpoint {
                (
                    colors.primary,
                    colors.primary_foreground,
                    Hsla {
                        a: 0.0,
                        ..colors.focus_ring
                    },
                )
            } else if in_range {
                (
                    colors.get(SemanticColor::Muted),
                    colors.get(SemanticColor::SurfaceElevatedForeground),
                    Hsla {
                        a: 0.0,
                        ..colors.focus_ring
                    },
                )
            } else if is_focused {
                (
                    Hsla {
                        a: 0.0,
                        ..colors.primary
                    },
                    colors.get(SemanticColor::Foreground),
                    colors.focus_ring,
                )
            } else if is_today {
                (
                    Hsla {
                        a: 0.0,
                        ..colors.primary
                    },
                    colors.get(SemanticColor::Foreground),
                    colors.primary,
                )
            } else {
                (
                    Hsla {
                        a: 0.0,
                        ..colors.primary
                    },
                    colors.get(SemanticColor::Foreground),
                    Hsla {
                        a: 0.0,
                        ..colors.focus_ring
                    },
                )
            };

            let mut cell_el = div()
                .id((id.clone(), date.format_iso()))
                .w(cell)
                .h(cell)
                .flex()
                .items_center()
                .justify_center()
                .rounded_token(tokens, Radius::Sm)
                .border_1()
                .border_color(border)
                .bg(bg)
                .typography_token(tokens, TextSize::Base, Weight::Normal, LineHeight::Snug)
                .text_color(fg)
                .cursor(if cell_disabled {
                    CursorStyle::OperationNotAllowed
                } else {
                    CursorStyle::PointingHand
                })
                .child(day.to_string());
            if !cell_disabled && !is_selected && !is_endpoint && !in_range {
                let hover_bg = colors.get(SemanticColor::Muted);
                cell_el = cell_el.hover(move |style| style.bg(hover_bg));
            }
            if !cell_disabled && let Some(handler) = &on_commit {
                let handler = handler.clone();
                cell_el = cell_el.on_click(move |_event, window, cx| handler(date, window, cx));
            }

            let mut info = AccessibilityInfo::for_role(SemanticRole::GridCell);
            info.name = Some(date.format_iso().into());
            info.selected = Some(is_selected || is_endpoint);
            info.disabled = cell_disabled;
            let commit_cell = on_commit.clone();
            // Semantic path = click path: `Invoke`/`Select`/
            // `AddToSelection` all call the same `on_commit`
            // handler a click calls (for the range picker that is
            // the shared pending-start logic, so a second semantic
            // selection completes the range exactly like a second
            // click). `AddToSelection` ("make this date part of
            // the selection") selects this date, mirroring the
            // single-select handlers in `tabs`/`table`.
            // `RemoveFromSelection` stays unsupported: there is
            // no deselect-to-`None` callback in this contract.
            // This wrapper is the cell's only a11y handler node:
            // it carries the `GridCell` info (ISO date name,
            // selected/disabled state) exactly once.
            let semantic_handler: crate::semantic_actions::SemanticActionHandler =
                Rc::new(move |action, _bounds, window, cx| {
                    use crate::semantic_actions::{ActionError, SemanticAction};
                    match action {
                        SemanticAction::Invoke
                        | SemanticAction::Select
                        | SemanticAction::AddToSelection => {}
                        _ => return Err(ActionError::Unsupported),
                    }
                    if cell_disabled {
                        return Err(ActionError::Disabled);
                    }
                    let Some(handler) = &commit_cell else {
                        return Err(ActionError::Unsupported);
                    };
                    handler(date, window, cx);
                    Ok(())
                });
            let cell_el = crate::accessibility::wrap_accessible_with_actions(
                cell_el.into_any_element(),
                info,
                None,
                semantic_handler,
            );
            day_row = day_row.child(cell_el);
        } else {
            day_row = day_row.child(div().w(cell).h(cell));
        }
        if slot % 7 == 6 {
            grid = grid.child(day_row);
            day_row = div().flex().flex_row();
        }
    }

    // Body by view: day grid, month picker, or year picker.
    // Month/year cells reuse the day-cell colour language
    // (primary = current period, primary border = today).
    let body_grid: Div = match view {
        CalendarView::Day => div().flex().flex_col().child(weekday_row).child(grid),
        CalendarView::Month => {
            let mut mg = div().flex().flex_col().gap(tokens.spacing(1.0));
            for row_i in 0..4_u32 {
                let mut r = div().flex().flex_row().gap(tokens.spacing(1.0));
                for col_i in 0..3_u32 {
                    let m = row_i * 3 + col_i + 1;
                    let first = PlainDate {
                        year: month.year,
                        month: m,
                        day: 1,
                    };
                    let last = first.last_of_month();
                    let cell_disabled = disabled
                        || max_date.is_some_and(|hi| first > hi)
                        || min_date.is_some_and(|lo| last < lo);
                    let is_view_month = m == month.month;
                    let is_today_month = today.year == month.year && today.month == m;
                    let (bg, fg, border) = if cell_disabled {
                        (
                            Hsla {
                                a: 0.0,
                                ..colors.primary
                            },
                            colors.get(SemanticColor::DisabledForeground),
                            Hsla {
                                a: 0.0,
                                ..colors.focus_ring
                            },
                        )
                    } else if is_view_month {
                        (
                            colors.primary,
                            colors.primary_foreground,
                            Hsla {
                                a: 0.0,
                                ..colors.focus_ring
                            },
                        )
                    } else if is_today_month {
                        (
                            Hsla {
                                a: 0.0,
                                ..colors.primary
                            },
                            colors.get(SemanticColor::Foreground),
                            colors.primary,
                        )
                    } else {
                        (
                            Hsla {
                                a: 0.0,
                                ..colors.primary
                            },
                            colors.get(SemanticColor::Foreground),
                            Hsla {
                                a: 0.0,
                                ..colors.focus_ring
                            },
                        )
                    };
                    let mut cell_el = div()
                        .id((id.clone(), format!("month-{m}")))
                        .w(cell * 2.25)
                        .h(cell)
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_token(tokens, Radius::Sm)
                        .border_1()
                        .border_color(border)
                        .bg(bg)
                        .typography_token(tokens, TextSize::Base, Weight::Normal, LineHeight::Snug)
                        .text_color(fg)
                        .cursor(if cell_disabled {
                            gpui::CursorStyle::OperationNotAllowed
                        } else {
                            gpui::CursorStyle::PointingHand
                        })
                        .child(MONTH_NAMES[(m - 1) as usize][..3].to_string());
                    if !cell_disabled {
                        let hover_bg = colors.get(SemanticColor::Muted);
                        cell_el = cell_el.hover(move |style| style.bg(hover_bg));
                        let month_handler = on_month_change.clone();
                        let focus_handler = on_focus_change.clone();
                        let view_handler = on_view_change.clone();
                        let target_month = first;
                        let target_focused = find_enabled(
                            PlainDate {
                                year: month.year,
                                month: m,
                                day: focused.day.min(last.day),
                            },
                            1,
                            min_date,
                            max_date,
                            disabled_pred.as_ref(),
                        );
                        cell_el = cell_el.on_click(move |_event, window, cx| {
                            if let Some(h) = &month_handler {
                                h(target_month, window, cx);
                            }
                            if let Some(h) = &focus_handler {
                                h(target_focused, window, cx);
                            }
                            if let Some(h) = &view_handler {
                                h(CalendarView::Day, window, cx);
                            }
                        });
                    }
                    let mut info = AccessibilityInfo::for_role(SemanticRole::GridCell);
                    info.name =
                        Some(format!("{} {}", MONTH_NAMES[(m - 1) as usize], month.year).into());
                    info.selected = Some(is_view_month);
                    info.disabled = cell_disabled;
                    let cell_el = crate::accessibility::wrap_accessible(
                        cell_el.into_any_element(),
                        info,
                        None,
                    );
                    r = r.child(cell_el);
                }
                mg = mg.child(r);
            }
            mg
        }
        CalendarView::Year => {
            let decade_start = month.year - month.year.rem_euclid(10);
            let mut yg = div().flex().flex_col().gap(tokens.spacing(1.0));
            for row_i in 0..4_i32 {
                let mut r = div().flex().flex_row().gap(tokens.spacing(1.0));
                for col_i in 0..3_i32 {
                    let y = decade_start - 1 + row_i * 3 + col_i;
                    let first = PlainDate {
                        year: y,
                        month: 1,
                        day: 1,
                    };
                    let last = PlainDate {
                        year: y,
                        month: 12,
                        day: 31,
                    };
                    let cell_disabled = disabled
                        || max_date.is_some_and(|hi| first > hi)
                        || min_date.is_some_and(|lo| last < lo);
                    let out_of_decade = y < decade_start || y > decade_start + 9;
                    let is_current_year = y == month.year;
                    let is_today_year = y == today.year;
                    let (bg, fg, border) = if cell_disabled {
                        (
                            Hsla {
                                a: 0.0,
                                ..colors.primary
                            },
                            colors.get(SemanticColor::DisabledForeground),
                            Hsla {
                                a: 0.0,
                                ..colors.focus_ring
                            },
                        )
                    } else if is_current_year {
                        (
                            colors.primary,
                            colors.primary_foreground,
                            Hsla {
                                a: 0.0,
                                ..colors.focus_ring
                            },
                        )
                    } else if is_today_year {
                        (
                            Hsla {
                                a: 0.0,
                                ..colors.primary
                            },
                            colors.get(SemanticColor::Foreground),
                            colors.primary,
                        )
                    } else if out_of_decade {
                        (
                            Hsla {
                                a: 0.0,
                                ..colors.primary
                            },
                            colors.get(SemanticColor::MutedForeground),
                            Hsla {
                                a: 0.0,
                                ..colors.focus_ring
                            },
                        )
                    } else {
                        (
                            Hsla {
                                a: 0.0,
                                ..colors.primary
                            },
                            colors.get(SemanticColor::Foreground),
                            Hsla {
                                a: 0.0,
                                ..colors.focus_ring
                            },
                        )
                    };
                    let mut cell_el = div()
                        .id((id.clone(), format!("year-{y}")))
                        .w(cell * 2.25)
                        .h(cell)
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_token(tokens, Radius::Sm)
                        .border_1()
                        .border_color(border)
                        .bg(bg)
                        .typography_token(tokens, TextSize::Base, Weight::Normal, LineHeight::Snug)
                        .text_color(fg)
                        .cursor(if cell_disabled {
                            gpui::CursorStyle::OperationNotAllowed
                        } else {
                            gpui::CursorStyle::PointingHand
                        })
                        .child(y.to_string());
                    if !cell_disabled {
                        let hover_bg = colors.get(SemanticColor::Muted);
                        cell_el = cell_el.hover(move |style| style.bg(hover_bg));
                        let month_handler = on_month_change.clone();
                        let focus_handler = on_focus_change.clone();
                        let view_handler = on_view_change.clone();
                        let target_month = PlainDate {
                            year: y,
                            month: month.month,
                            day: 1,
                        };
                        let target_focused = find_enabled(
                            focused.add_years(y - focused.year),
                            1,
                            min_date,
                            max_date,
                            disabled_pred.as_ref(),
                        );
                        cell_el = cell_el.on_click(move |_event, window, cx| {
                            if let Some(h) = &month_handler {
                                h(target_month, window, cx);
                            }
                            if let Some(h) = &focus_handler {
                                h(target_focused, window, cx);
                            }
                            if let Some(h) = &view_handler {
                                h(CalendarView::Month, window, cx);
                            }
                        });
                    }
                    let mut info = AccessibilityInfo::for_role(SemanticRole::GridCell);
                    info.name = Some(y.to_string().into());
                    info.selected = Some(is_current_year);
                    info.disabled = cell_disabled;
                    let cell_el = crate::accessibility::wrap_accessible(
                        cell_el.into_any_element(),
                        info,
                        None,
                    );
                    r = r.child(cell_el);
                }
                yg = yg.child(r);
            }
            yg
        }
    };

    let mut container = div()
        .id(id.clone())
        .flex()
        .flex_col()
        .gap(tokens.spacing(1.0))
        .child(header)
        .child(body_grid);

    // Keyboard: arrows move by day/week, PageUp/PageDown by month,
    // Home/End to month bounds, Enter/Space selects the focused day.
    if !disabled
        && view == CalendarView::Day
        && let Some(handle) = &focus_handle
    {
        container = container.track_focus(handle).tab_stop(true);
        let ring = colors.focus_ring;
        container = container.focus(move |style| style.border_color(ring));
        let commit_key = on_commit.clone();
        let month_key = on_month_change.clone();
        let focus_key = on_focus_change.clone();
        let pred_key = disabled_pred.clone();
        if focus_key.is_some() {
            container = container.on_key_down(move |event: &KeyDownEvent, window, cx| {
                let Some(focus_handler) = &focus_key else {
                    return;
                };
                let next = match event.keystroke.key.as_str() {
                    "left" => Some(find_enabled(
                        focused.add_days(-1),
                        -1,
                        min_date,
                        max_date,
                        pred_key.as_ref(),
                    )),
                    "right" => Some(find_enabled(
                        focused.add_days(1),
                        1,
                        min_date,
                        max_date,
                        pred_key.as_ref(),
                    )),
                    "up" => Some(find_enabled(
                        focused.add_days(-7),
                        -7,
                        min_date,
                        max_date,
                        pred_key.as_ref(),
                    )),
                    "down" => Some(find_enabled(
                        focused.add_days(7),
                        7,
                        min_date,
                        max_date,
                        pred_key.as_ref(),
                    )),
                    "pageup" => Some(find_enabled(
                        focused.add_months(-1),
                        -1,
                        min_date,
                        max_date,
                        pred_key.as_ref(),
                    )),
                    "pagedown" => Some(find_enabled(
                        focused.add_months(1),
                        1,
                        min_date,
                        max_date,
                        pred_key.as_ref(),
                    )),
                    "home" => Some(find_enabled(
                        focused.first_of_month(),
                        -1,
                        min_date,
                        max_date,
                        pred_key.as_ref(),
                    )),
                    "end" => Some(find_enabled(
                        focused.last_of_month(),
                        1,
                        min_date,
                        max_date,
                        pred_key.as_ref(),
                    )),
                    "enter" | "space" => {
                        if date_enabled(focused, min_date, max_date, pred_key.as_ref())
                            && let Some(handler) = &commit_key
                        {
                            handler(focused, window, cx);
                        }
                        None
                    }
                    _ => None,
                };
                if let Some(next) = next {
                    focus_handler(next, window, cx);
                    if next.first_of_month() != month
                        && let Some(handler) = &month_key
                    {
                        handler(next.first_of_month(), window, cx);
                    }
                }
            });
        }
    }

    container
}

fn clamp_date(date: PlainDate, min: Option<PlainDate>, max: Option<PlainDate>) -> PlainDate {
    date.clamp_to(min, max)
}

/// Wrap a user month-change handler so an uncontrolled handle is
/// updated first (mirrors the `Select` uncontrolled pattern).
fn wrap_month_for_cal(
    handle: Option<&CalendarHandle>,
    user: Option<&DateMonthChangeHandler>,
) -> Option<DateMonthChangeHandler> {
    match (handle, user) {
        (None, None) => None,
        (Some(h), user) => {
            let h = h.clone();
            let user = user.cloned();
            Some(Rc::new(move |month, window, cx| {
                h.0.borrow_mut().month = month.first_of_month();
                if let Some(u) = &user {
                    u(month, window, cx);
                }
                crate::motion::request_frame_coalesced(window);
            }))
        }
        (None, user) => user.cloned(),
    }
}

fn wrap_focus_for_cal(
    handle: Option<&CalendarHandle>,
    user: Option<&DateFocusChangeHandler>,
) -> Option<DateFocusChangeHandler> {
    match (handle, user) {
        (None, None) => None,
        (Some(h), user) => {
            let h = h.clone();
            let user = user.cloned();
            Some(Rc::new(move |date, window, cx| {
                {
                    let mut state = h.0.borrow_mut();
                    state.focused = date;
                    state.month = date.first_of_month();
                }
                if let Some(u) = &user {
                    u(date, window, cx);
                }
                crate::motion::request_frame_coalesced(window);
            }))
        }
        (None, user) => user.cloned(),
    }
}

/// Wrap a user view-change handler so uncontrolled handle /
/// view-handle state is updated first (mirrors the other
/// calendar wrappers).
fn wrap_view_for_cal(
    handle: Option<CalendarHandle>,
    view_handle: Option<CalendarViewHandle>,
    user: Option<CalendarViewChangeHandler>,
) -> Option<CalendarViewChangeHandler> {
    if handle.is_none() && view_handle.is_none() && user.is_none() {
        return None;
    }
    Some(Rc::new(move |view, window, cx| {
        if let Some(h) = &handle {
            h.0.borrow_mut().view = view;
        }
        if let Some(vh) = &view_handle {
            vh.set(view);
        }
        if let Some(u) = &user {
            u(view, window, cx);
        }
        crate::motion::request_frame_coalesced(window);
    }))
}

fn wrap_commit_for_cal(
    handle: Option<&CalendarHandle>,
    user: Option<&DateSelectHandler>,
) -> Option<DateSelectHandler> {
    match (handle, user) {
        (None, None) => None,
        (Some(h), user) => {
            let h = h.clone();
            let user = user.cloned();
            Some(Rc::new(move |date, window, cx| {
                h.0.borrow_mut().set_value(Some(date));
                if let Some(u) = &user {
                    u(date, window, cx);
                }
                crate::motion::request_frame_coalesced(window);
            }))
        }
        (None, user) => user.cloned(),
    }
}

// ---------------------------------------------------------------------------
// Calendar
// ---------------------------------------------------------------------------

/// Reusable calendar configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CalendarConfig {
    /// Disabled state.
    pub disabled: Option<bool>,
    /// First column of the weekday header.
    pub first_weekday: Option<Weekday>,
    /// Base + conditional styles.
    pub styles: StyleProps,
    /// Motion applied to the whole component (config-level).
    pub motion: Option<crate::motion::AnimationConfig>,
    /// Trigger for `motion`.
    pub motion_trigger: crate::motion::AnimationTrigger,
    /// Surface effect applied to the whole component.
    pub effect: Option<Box<crate::effects::EffectConfig>>,
    /// Accessibility defaults.
    pub accessibility: crate::accessibility::AccessibilityConfig,
    /// Custom visual variant style (merged under explicit styles).
    pub custom_variant: Option<crate::style::Style>,
}

impl CalendarConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> CalendarConfig {
        CalendarConfig {
            disabled: None,
            first_weekday: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set disabled.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> CalendarConfig {
        self.disabled = Some(value);
        self
    }

    /// Set first weekday column.
    #[must_use]
    pub const fn first_weekday(mut self, value: Weekday) -> CalendarConfig {
        self.first_weekday = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> CalendarConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> CalendarConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> CalendarConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> CalendarConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> CalendarConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> CalendarConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }

    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub const fn custom_variant(mut self, style: crate::style::Style) -> CalendarConfig {
        self.custom_variant = Some(style);
        self
    }
}

/// Month-grid calendar: weekday header, day cells, today marker,
/// selected day, min/max bounds, an optional disabled-dates
/// predicate, prev/next month navigation, and keyboard navigation
/// (with a focus handle).
///
/// Minimal (controlled):
///
/// ```rust
/// use plainui::prelude::*;
/// let due = PlainDate::new(2026, 3, 15).unwrap();
/// let cal = Calendar::new("due", Some(due))
///     .on_select(|_date, _w, _cx| {});
/// ```
///
/// Uncontrolled (state lives in a shared handle):
///
/// ```rust
/// use plainui::prelude::*;
/// let handle = CalendarHandle::new(None);
/// let cal = Calendar::uncontrolled("due", handle.clone());
/// assert_eq!(handle.get(), None);
/// ```
pub struct Calendar {
    id: ElementId,
    theme: Option<Theme>,
    value: Option<PlainDate>,
    handle: Option<CalendarHandle>,
    month: Option<PlainDate>,
    focused_date: Option<PlainDate>,
    today: Option<PlainDate>,
    min_date: Option<PlainDate>,
    max_date: Option<PlainDate>,
    disabled_pred: Option<DisabledDatePredicate>,
    first_weekday: Weekday,
    disabled: bool,
    focus_handle: Option<FocusHandle>,
    on_select: Option<DateSelectHandler>,
    on_month_change: Option<DateMonthChangeHandler>,
    on_focus_date_change: Option<DateFocusChangeHandler>,
    view_handle: Option<CalendarViewHandle>,
    on_view_change: Option<CalendarViewChangeHandler>,
    styles: StyleProps,
    accessibility: AccessibilityInfo,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
}

impl std::fmt::Debug for Calendar {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Calendar")
            .field("value", &self.value)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl Calendar {
    /// New calendar with the controlled `value` (`None` = no selection).
    #[must_use]
    pub fn new(id: impl Into<ElementId>, value: Option<PlainDate>) -> Calendar {
        let mut calendar = Calendar {
            id: id.into(),
            theme: None,
            value,
            handle: None,
            month: None,
            focused_date: None,
            today: None,
            min_date: None,
            max_date: None,
            disabled_pred: None,
            first_weekday: Weekday::Monday,
            disabled: false,
            focus_handle: None,
            on_select: None,
            on_month_change: None,
            on_focus_date_change: None,
            view_handle: None,
            on_view_change: None,
            styles: StyleProps::default(),
            accessibility: AccessibilityInfo::for_role(SemanticRole::Grid),
            motion: None,
            effect: None,
        };
        let defaults = crate::config::current().calendar.clone();
        if let Some(v) = defaults.disabled {
            calendar.disabled = v;
        }
        if let Some(v) = defaults.first_weekday {
            calendar.first_weekday = v;
        }
        if let Some(motion) = defaults.motion {
            calendar.motion = Some((motion, defaults.motion_trigger));
        }
        if let Some(effect) = defaults.effect {
            calendar.effect = Some(*effect);
        }
        calendar.config((*crate::config::current().calendar).clone())
    }

    /// Uncontrolled calendar backed by a shared [`CalendarHandle`]:
    /// selection, viewed month, and keyboard focus write through the
    /// handle (and still fire the handlers when set); rendering
    /// reads the handle's current state.
    #[must_use]
    pub fn uncontrolled(id: impl Into<ElementId>, handle: CalendarHandle) -> Calendar {
        let value = handle.get();
        Calendar {
            handle: Some(handle),
            ..Calendar::new(id, value)
        }
    }

    common_builders!(Calendar);

    /// Shared view-mode state for controlled use (day/month/year
    /// drill-down). Uncontrolled calendars carry the view in
    /// their handle and ignore this.
    #[must_use]
    pub fn view_handle(mut self, handle: CalendarViewHandle) -> Calendar {
        self.view_handle = Some(handle);
        self
    }

    /// View-change handler (header click cycles day -> month ->
    /// year). Also fired in uncontrolled mode after the handle
    /// state updates.
    #[must_use]
    pub fn on_view_change(
        mut self,
        handler: impl Fn(CalendarView, &mut Window, &mut App) + 'static,
    ) -> Calendar {
        self.on_view_change = Some(std::rc::Rc::new(handler));
        self
    }

    /// Apply a reusable [`CalendarConfig`]: only set fields are applied;
    /// later builders override the config. Constructors auto-apply the
    /// active global/scoped config (precedence: built-in defaults →
    /// global/scoped config → explicit `.config(..)` → builders).
    #[must_use]
    pub fn config(mut self, config: CalendarConfig) -> Calendar {
        if let Some(v) = config.disabled {
            self.disabled = v;
        }
        if let Some(v) = config.first_weekday {
            self.first_weekday = v;
        }
        self.styles = self.styles.merge(config.styles);
        self.accessibility.merge_config(&config.accessibility);
        if let Some(custom) = config.custom_variant {
            self.styles.style = custom.merge(self.styles.style);
        }
        if let Some(motion) = config.motion {
            self.motion = Some((motion, config.motion_trigger));
        }
        if let Some(effect) = config.effect {
            self.effect = Some(*effect);
        }
        self
    }

    /// Disabled state (no selection, no navigation, no keyboard).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Calendar {
        self.disabled = disabled;
        self
    }

    /// Earliest selectable date (inclusive).
    #[must_use]
    pub fn min_date(mut self, min: PlainDate) -> Calendar {
        self.min_date = Some(min);
        self
    }

    /// Latest selectable date (inclusive).
    #[must_use]
    pub fn max_date(mut self, max: PlainDate) -> Calendar {
        self.max_date = Some(max);
        self
    }

    /// Disable dates matching `predicate` (in addition to bounds).
    #[must_use]
    pub fn disable_where(mut self, predicate: impl Fn(PlainDate) -> bool + 'static) -> Calendar {
        self.disabled_pred = Some(Rc::new(predicate));
        self
    }

    /// First column of the weekday header (default Monday).
    #[must_use]
    pub fn first_weekday(mut self, weekday: Weekday) -> Calendar {
        self.first_weekday = weekday;
        self
    }

    /// Viewed month (any day of it; normalized internally). Defaults
    /// to the selected date's month, else today's month.
    #[must_use]
    pub fn month(mut self, month: PlainDate) -> Calendar {
        self.month = Some(month.first_of_month());
        self
    }

    /// Keyboard-focused date (defaults to the selected date, else today).
    #[must_use]
    pub fn focused_date(mut self, date: PlainDate) -> Calendar {
        self.focused_date = Some(date);
        self
    }

    /// Override "today" (today marker; default: system date).
    #[must_use]
    pub fn today(mut self, today: PlainDate) -> Calendar {
        self.today = Some(today);
        self
    }

    /// Focus handle enabling keyboard navigation + tab focus.
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> Calendar {
        self.focus_handle = Some(handle);
        self
    }

    /// Selection handler (day click, or Enter/Space on the focused day).
    #[must_use]
    pub fn on_select(
        mut self,
        handler: impl Fn(PlainDate, &mut Window, &mut App) + 'static,
    ) -> Calendar {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Viewed-month handler (prev/next buttons and keyboard
    /// navigation crossing a month boundary).
    #[must_use]
    pub fn on_month_change(
        mut self,
        handler: impl Fn(PlainDate, &mut Window, &mut App) + 'static,
    ) -> Calendar {
        self.on_month_change = Some(Rc::new(handler));
        self
    }

    /// Focused-date handler (keyboard navigation).
    #[must_use]
    pub fn on_focus_date_change(
        mut self,
        handler: impl Fn(PlainDate, &mut Window, &mut App) + 'static,
    ) -> Calendar {
        self.on_focus_date_change = Some(Rc::new(handler));
        self
    }
}

impl IntoElement for Calendar {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let today = self.today.unwrap_or_else(PlainDate::today);
        let (value, month, focused) = if let Some(handle) = &self.handle {
            let state = handle.0.borrow();
            (state.value, state.month, state.focused)
        } else {
            let month = self
                .month
                .or_else(|| self.value.map(PlainDate::first_of_month))
                .unwrap_or_else(|| today.first_of_month());
            let focused = self.focused_date.or(self.value).unwrap_or(today);
            (self.value, month, focused)
        };
        let focused = clamp_date(focused, self.min_date, self.max_date);

        let on_commit = wrap_commit_for_cal(self.handle.as_ref(), self.on_select.as_ref());
        let on_month_change =
            wrap_month_for_cal(self.handle.as_ref(), self.on_month_change.as_ref());
        let on_focus_change =
            wrap_focus_for_cal(self.handle.as_ref(), self.on_focus_date_change.as_ref());
        let view_mode = if let Some(handle) = &self.handle {
            handle.0.borrow().view
        } else if let Some(view_handle) = &self.view_handle {
            view_handle.get()
        } else {
            CalendarView::Day
        };
        let on_view_change = wrap_view_for_cal(
            self.handle.clone(),
            self.view_handle.clone(),
            self.on_view_change.clone(),
        );

        let mut a11y_info = self.accessibility.clone();
        a11y_info.disabled = self.disabled;
        let a11y_focus = self.focus_handle.clone();

        let core = render_calendar(CalCore {
            id: self.id.clone(),
            theme: theme.clone(),
            month: month.first_of_month(),
            selected: value,
            focused,
            today,
            min_date: self.min_date,
            max_date: self.max_date,
            disabled_pred: self.disabled_pred.clone(),
            first_weekday: self.first_weekday,
            disabled: self.disabled,
            range_start: None,
            range_end: None,
            nav: NavMode::Both,
            focus_handle: self.focus_handle.clone(),
            on_commit,
            on_month_change,
            on_focus_change,
            view_mode,
            on_view_change,
        });
        let core = self.styles.apply_all(core, &theme, self.disabled);
        let comp_id = self.id.clone();
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let comp_theme = self.theme.clone();
        crate::accessibility::wrap_accessible(
            crate::motion::wrap_config_motion_effect(
                core.into_any_element(),
                Some(&comp_id),
                motion_cfg,
                effect_cfg,
                comp_theme,
            ),
            a11y_info,
            a11y_focus,
        )
    }
}

// ---------------------------------------------------------------------------
// Shared picker trigger + anchored layer assembly (Select pattern)
// ---------------------------------------------------------------------------

/// Trigger surface shared by the three pickers (mirrors `Select`'s
/// trigger: input background/border, chevron, focus ring, and
/// keyboard open keys when a focus handle is attached).
#[allow(clippy::too_many_arguments)]
fn picker_trigger(
    id: ElementId,
    theme: &Theme,
    open: bool,
    disabled: bool,
    text: gpui::SharedString,
    is_placeholder: bool,
    focus_handle: Option<&FocusHandle>,
    on_open_change: Option<&PickerOpenHandler>,
) -> Stateful<Div> {
    let tokens = &theme.tokens;
    let colors = &theme.colors;
    let background = if disabled {
        colors.get(SemanticColor::Disabled)
    } else {
        colors.get(SemanticColor::Input)
    };
    let foreground = if disabled {
        colors.get(SemanticColor::DisabledForeground)
    } else if is_placeholder {
        colors.get(SemanticColor::MutedForeground)
    } else {
        colors.get(SemanticColor::InputForeground)
    };
    let mut trigger = div()
        .id(id)
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .h(tokens.control_height(ControlSize::Md))
        .px(tokens.spacing(3.0))
        .rounded_token(tokens, Radius::Md)
        .border_1()
        .border_color(colors.input_border)
        .bg(background)
        .text_color(foreground)
        .typography_token(tokens, TextSize::Base, Weight::Normal, LineHeight::Snug)
        .cursor(if disabled {
            CursorStyle::OperationNotAllowed
        } else {
            CursorStyle::PointingHand
        })
        .child(div().child(text))
        .child(
            div()
                .typography_token(tokens, TextSize::Sm, Weight::Normal, LineHeight::Snug)
                .child(if open {
                    crate::icons::Icon::semantic(crate::icons::SemanticIcon::ChevronUp)
                        .size(16.0)
                        .into_any_element()
                } else {
                    crate::icons::Icon::semantic(crate::icons::SemanticIcon::ChevronDown)
                        .size(16.0)
                        .into_any_element()
                }),
        );

    if !disabled && let Some(handle) = focus_handle {
        trigger = trigger.track_focus(handle).tab_stop(true);
        let ring = colors.focus_ring;
        trigger = trigger.focus(move |style| style.border_color(ring));
        if let Some(handler) = on_open_change.cloned() {
            trigger = trigger.on_key_down(move |event: &KeyDownEvent, window, cx| {
                match event.keystroke.key.as_str() {
                    "enter" | "space" => handler(!open, window, cx),
                    "down" | "up" => {
                        if !open {
                            handler(true, window, cx);
                        }
                    }
                    "escape" if open => {
                        handler(false, window, cx);
                    }
                    _ => {}
                }
            });
        }
    }
    trigger
}

/// Assemble the controlled anchored popover (mirrors `Select`):
/// controlled open forwards to `on_open_change`; a disabled picker
/// cannot open spontaneously (`TriggerMode::Programmatic`).
#[allow(clippy::too_many_arguments)]
fn picker_layer(
    trigger: AnyElement,
    builder: crate::components::overlay_layer::OverlayContentBuilder,
    open: bool,
    disabled: bool,
    on_open_change: Option<PickerOpenHandler>,
    focus_handle: Option<FocusHandle>,
    id: ElementId,
    theme: Option<Theme>,
    stack_name: &'static str,
) -> AnyElement {
    let on_open_layer: crate::components::overlay_layer::OpenChangeHandler =
        Rc::new(move |open_now, _reason, window, cx| {
            if let Some(handler) = &on_open_change {
                handler(open_now, window, cx);
            }
        });
    crate::components::overlay_layer::AnchoredLayer::new(
        trigger,
        builder,
        crate::overlay::OverlayConfig::new()
            .preferred(crate::overlay::OverlayPlacement::BottomStart)
            .gap_px(4.0),
        crate::overlay::DismissConfig::new(),
        crate::overlay::OverlayKind::Menu,
        crate::components::overlay_layer::LayerMode::Anchored,
    )
    .controlled(Some(open && !disabled), Some(on_open_layer))
    .trigger_mode(if disabled {
        crate::components::overlay_layer::TriggerMode::Programmatic
    } else {
        crate::components::overlay_layer::TriggerMode::Click
    })
    .trigger_focus(focus_handle)
    .id_hint(Some(id))
    .theme(theme)
    .stack_name(stack_name)
    .exit_duration(std::time::Duration::from_millis(100))
    .into_any_element()
}

/// Semantic toggle handler for a picker trigger (mirrors `Select`).
///
/// The trigger surface (`picker_trigger`) is a plain `div`, not a
/// `Button`, so this is its only handler node (applied once, over
/// the whole component, exactly as `Select` wraps its root).
/// `OverlayTriggerBehavior::handle_action` maps `Expand` → open,
/// `Collapse`/`Dismiss` → close (the same `on_open_change(false)`
/// the Escape key runs), and `Invoke` → toggle, all through the
/// same `on_open_change` the click/Enter/Space paths use; a
/// disabled picker yields `ActionError::Disabled` from the
/// behavior, and any other action is `Unsupported`.
fn picker_semantic(
    open: bool,
    disabled: bool,
    on_open_change: Option<PickerOpenHandler>,
) -> crate::semantic_actions::SemanticActionHandler {
    let trigger_behavior =
        crate::interaction::OverlayTriggerBehavior::controlled(open).disabled(disabled);
    Rc::new(move |action, _bounds, window, cx| {
        let Some(handler) = &on_open_change else {
            return Err(crate::semantic_actions::ActionError::Unsupported);
        };
        let mut behavior = trigger_behavior;
        let next = behavior.handle_action(action)?;
        handler(next, window, cx);
        Ok(())
    })
}

/// Popover panel surface shared by the pickers.
fn picker_panel(theme: &Theme) -> Div {
    let tokens = &theme.tokens;
    let colors = &theme.colors;
    div()
        .flex()
        .flex_col()
        .rounded_token(tokens, Radius::Md)
        .border_1()
        .border_color(colors.get(SemanticColor::Border))
        .bg(colors.get(SemanticColor::SurfaceElevated))
        .shadow_theme(theme, crate::tokens::ShadowLevel::Lg)
        .p(tokens.spacing(2.0))
}

// ---------------------------------------------------------------------------
// DatePicker
// ---------------------------------------------------------------------------

/// Reusable date-picker configuration (static data only; callbacks
/// and runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DatePickerConfig {
    /// Placeholder text shown with no value.
    pub placeholder: Option<&'static str>,
    /// Disabled state.
    pub disabled: Option<bool>,
    /// First column of the calendar weekday header.
    pub first_weekday: Option<Weekday>,
    /// Base + conditional styles.
    pub styles: StyleProps,
    /// Motion applied to the whole component (config-level).
    pub motion: Option<crate::motion::AnimationConfig>,
    /// Trigger for `motion`.
    pub motion_trigger: crate::motion::AnimationTrigger,
    /// Surface effect applied to the whole component.
    pub effect: Option<Box<crate::effects::EffectConfig>>,
    /// Accessibility defaults.
    pub accessibility: crate::accessibility::AccessibilityConfig,
    /// Custom visual variant style (merged under explicit styles).
    pub custom_variant: Option<crate::style::Style>,
}

impl DatePickerConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> DatePickerConfig {
        DatePickerConfig {
            placeholder: None,
            disabled: None,
            first_weekday: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set placeholder.
    #[must_use]
    pub const fn placeholder(mut self, value: &'static str) -> DatePickerConfig {
        self.placeholder = Some(value);
        self
    }

    /// Set disabled.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> DatePickerConfig {
        self.disabled = Some(value);
        self
    }

    /// Set first weekday column.
    #[must_use]
    pub const fn first_weekday(mut self, value: Weekday) -> DatePickerConfig {
        self.first_weekday = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> DatePickerConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> DatePickerConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> DatePickerConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> DatePickerConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> DatePickerConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> DatePickerConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }

    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub const fn custom_variant(mut self, style: crate::style::Style) -> DatePickerConfig {
        self.custom_variant = Some(style);
        self
    }
}

/// Date picker: a trigger showing the formatted date (or a
/// placeholder) that opens a [`Calendar`] popover. Selecting a day
/// commits via `on_change` and closes.
///
/// Minimal:
///
/// ```rust
/// use plainui::prelude::*;
/// let birthday = DatePicker::new("birthday", None)
///     .placeholder("Pick a date")
///     .on_change(|_date, _w, _cx| {});
/// ```
pub struct DatePicker {
    id: ElementId,
    theme: Option<Theme>,
    value: Option<PlainDate>,
    handle: Option<DatePickerHandle>,
    placeholder: gpui::SharedString,
    open: bool,
    disabled: bool,
    min_date: Option<PlainDate>,
    max_date: Option<PlainDate>,
    disabled_pred: Option<DisabledDatePredicate>,
    first_weekday: Weekday,
    month: Option<PlainDate>,
    focused_date: Option<PlainDate>,
    today: Option<PlainDate>,
    focus_handle: Option<FocusHandle>,
    on_change: Option<DateChangeHandler>,
    on_open_change: Option<PickerOpenHandler>,
    on_month_change: Option<DateMonthChangeHandler>,
    on_focus_date_change: Option<DateFocusChangeHandler>,
    view_handle: Option<CalendarViewHandle>,
    on_view_change: Option<CalendarViewChangeHandler>,
    styles: StyleProps,
    accessibility: AccessibilityInfo,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
}

impl std::fmt::Debug for DatePicker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DatePicker")
            .field("value", &self.value)
            .field("open", &self.open)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl DatePicker {
    /// New picker with the controlled `value` (`None` = placeholder).
    #[must_use]
    pub fn new(id: impl Into<ElementId>, value: Option<PlainDate>) -> DatePicker {
        let mut picker = DatePicker {
            id: id.into(),
            theme: None,
            value,
            handle: None,
            placeholder: "Select a date…".into(),
            open: false,
            disabled: false,
            min_date: None,
            max_date: None,
            disabled_pred: None,
            first_weekday: Weekday::Monday,
            month: None,
            focused_date: None,
            today: None,
            focus_handle: None,
            on_change: None,
            on_open_change: None,
            on_month_change: None,
            on_focus_date_change: None,
            view_handle: None,
            on_view_change: None,
            styles: StyleProps::default(),
            accessibility: AccessibilityInfo::for_role(SemanticRole::ComboBox),
            motion: None,
            effect: None,
        };
        let defaults = crate::config::current().date_picker.clone();
        if let Some(placeholder) = defaults.placeholder {
            picker.placeholder = placeholder.into();
        }
        if let Some(v) = defaults.disabled {
            picker.disabled = v;
        }
        if let Some(v) = defaults.first_weekday {
            picker.first_weekday = v;
        }
        if let Some(motion) = defaults.motion {
            picker.motion = Some((motion, defaults.motion_trigger));
        }
        if let Some(effect) = defaults.effect {
            picker.effect = Some(*effect);
        }
        picker.config((*crate::config::current().date_picker).clone())
    }

    /// Uncontrolled picker backed by a shared [`DatePickerHandle`]:
    /// selection writes through the handle (and still fires
    /// `on_change` when set); open state remains the controlled
    /// `open`/`on_open_change` props as with [`DatePicker::new`].
    #[must_use]
    pub fn uncontrolled(id: impl Into<ElementId>, handle: DatePickerHandle) -> DatePicker {
        let value = handle.get();
        DatePicker {
            handle: Some(handle),
            ..DatePicker::new(id, value)
        }
    }

    common_builders!(DatePicker);

    /// Shared view-mode state for controlled use (see `Calendar`).
    #[must_use]
    pub fn view_handle(mut self, handle: CalendarViewHandle) -> DatePicker {
        self.view_handle = Some(handle);
        self
    }

    /// View-change handler (header click cycles day -> month ->
    /// year in the popup calendar).
    #[must_use]
    pub fn on_view_change(
        mut self,
        handler: impl Fn(CalendarView, &mut Window, &mut App) + 'static,
    ) -> DatePicker {
        self.on_view_change = Some(std::rc::Rc::new(handler));
        self
    }

    /// Apply a reusable [`DatePickerConfig`]: only set fields are applied;
    /// later builders override the config. Constructors auto-apply the
    /// active global/scoped config (precedence: built-in defaults →
    /// global/scoped config → explicit `.config(..)` → builders).
    #[must_use]
    pub fn config(mut self, config: DatePickerConfig) -> DatePicker {
        if let Some(v) = config.placeholder {
            self.placeholder = v.into();
        }
        if let Some(v) = config.disabled {
            self.disabled = v;
        }
        if let Some(v) = config.first_weekday {
            self.first_weekday = v;
        }
        self.styles = self.styles.merge(config.styles);
        self.accessibility.merge_config(&config.accessibility);
        if let Some(custom) = config.custom_variant {
            self.styles.style = custom.merge(self.styles.style);
        }
        if let Some(motion) = config.motion {
            self.motion = Some((motion, config.motion_trigger));
        }
        if let Some(effect) = config.effect {
            self.effect = Some(*effect);
        }
        self
    }

    /// Placeholder shown with no value.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<gpui::SharedString>) -> DatePicker {
        self.placeholder = placeholder.into();
        self
    }

    /// Controlled open state.
    #[must_use]
    pub fn open(mut self, open: bool) -> DatePicker {
        self.open = open;
        self
    }

    /// Disabled state (trigger inert, popover cannot open).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> DatePicker {
        self.disabled = disabled;
        self
    }

    /// Earliest selectable date (inclusive).
    #[must_use]
    pub fn min_date(mut self, min: PlainDate) -> DatePicker {
        self.min_date = Some(min);
        self
    }

    /// Latest selectable date (inclusive).
    #[must_use]
    pub fn max_date(mut self, max: PlainDate) -> DatePicker {
        self.max_date = Some(max);
        self
    }

    /// Disable dates matching `predicate` (in addition to bounds).
    #[must_use]
    pub fn disable_where(mut self, predicate: impl Fn(PlainDate) -> bool + 'static) -> DatePicker {
        self.disabled_pred = Some(Rc::new(predicate));
        self
    }

    /// First column of the calendar weekday header (default Monday).
    #[must_use]
    pub fn first_weekday(mut self, weekday: Weekday) -> DatePicker {
        self.first_weekday = weekday;
        self
    }

    /// Viewed month in the popover (any day of it).
    #[must_use]
    pub fn month(mut self, month: PlainDate) -> DatePicker {
        self.month = Some(month.first_of_month());
        self
    }

    /// Focused date in the popover (marker only; popover keyboard
    /// navigation is driven by the standalone [`Calendar`]).
    #[must_use]
    pub fn focused_date(mut self, date: PlainDate) -> DatePicker {
        self.focused_date = Some(date);
        self
    }

    /// Override "today".
    #[must_use]
    pub fn today(mut self, today: PlainDate) -> DatePicker {
        self.today = Some(today);
        self
    }

    /// Focus handle for the trigger (tab focus + open keys).
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> DatePicker {
        self.focus_handle = Some(handle);
        self
    }

    /// Commit handler (also closes the popover).
    #[must_use]
    pub fn on_change(
        mut self,
        handler: impl Fn(PlainDate, &mut Window, &mut App) + 'static,
    ) -> DatePicker {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Open-state handler (controlled `open`).
    #[must_use]
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> DatePicker {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Viewed-month handler for the popover calendar.
    #[must_use]
    pub fn on_month_change(
        mut self,
        handler: impl Fn(PlainDate, &mut Window, &mut App) + 'static,
    ) -> DatePicker {
        self.on_month_change = Some(Rc::new(handler));
        self
    }

    /// Focused-date handler for the popover calendar.
    #[must_use]
    pub fn on_focus_date_change(
        mut self,
        handler: impl Fn(PlainDate, &mut Window, &mut App) + 'static,
    ) -> DatePicker {
        self.on_focus_date_change = Some(Rc::new(handler));
        self
    }
}

impl IntoElement for DatePicker {
    type Element = AnyElement;

    #[allow(clippy::too_many_lines)] // trigger + popover calendar assembly in one pass
    fn into_element(self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let today = self.today.unwrap_or_else(PlainDate::today);
        let (value, month, focused) = if let Some(handle) = &self.handle {
            let state = handle.0.borrow();
            (state.value, state.month, state.focused)
        } else {
            let month = self
                .month
                .or_else(|| self.value.map(PlainDate::first_of_month))
                .unwrap_or_else(|| today.first_of_month());
            let focused = self.focused_date.or(self.value).unwrap_or(today);
            (self.value, month, focused)
        };
        let focused = clamp_date(focused, self.min_date, self.max_date);
        let month = month.first_of_month();

        // Commit wrapper: uncontrolled handles write through first.
        let handle_c = self.handle.clone();
        let user_change = self.on_change.clone();
        let wrapped_change: Option<DateChangeHandler> = match (&handle_c, &user_change) {
            (None, None) => None,
            (Some(h), user) => {
                let h = h.clone();
                let user = user.clone();
                Some(Rc::new(move |date, window, cx| {
                    h.0.borrow_mut().set_value(Some(date));
                    if let Some(u) = &user {
                        u(date, window, cx);
                    }
                }))
            }
            (None, user) => user.clone(),
        };

        // Month/focus wrappers for the popover calendar.
        let dp_handle = self.handle.clone().map(|h| CalendarHandle(h.0.clone()));
        let on_month_change = wrap_month_for_cal(dp_handle.as_ref(), self.on_month_change.as_ref());
        let on_focus_change =
            wrap_focus_for_cal(dp_handle.as_ref(), self.on_focus_date_change.as_ref());

        let pop_id = self.id.clone();
        let cal_id: ElementId = (pop_id.clone(), "calendar").into();
        let view_handle_dp = self.view_handle.clone();
        let on_view_change_dp = wrap_view_for_cal(
            dp_handle.clone(),
            self.view_handle.clone(),
            self.on_view_change.clone(),
        );
        let dp_view_handle = dp_handle.clone();
        let min_date = self.min_date;
        let max_date = self.max_date;
        let pred = self.disabled_pred.clone();
        let first_weekday = self.first_weekday;
        let builder: crate::components::overlay_layer::OverlayContentBuilder = Rc::new(
            move |ctx: &crate::components::overlay_layer::LayerContext| {
                let actions = ctx.actions.clone();
                let commit: Option<DateSelectHandler> =
                    wrapped_change.as_ref().map(|h| -> DateSelectHandler {
                        let h = h.clone();
                        Rc::new(move |date: PlainDate, window: &mut Window, cx: &mut App| {
                            h(date, window, cx);
                            actions.close(
                                window,
                                cx,
                                crate::overlay::DismissReason::ActionSelected,
                            );
                        })
                    });
                let view_mode = if let Some(handle) = &dp_view_handle {
                    handle.0.borrow().view
                } else if let Some(view_handle) = &view_handle_dp {
                    view_handle.get()
                } else {
                    CalendarView::Day
                };
                let core = render_calendar(CalCore {
                    id: cal_id.clone(),
                    theme: ctx.theme.clone(),
                    month,
                    selected: value,
                    focused,
                    today,
                    min_date,
                    max_date,
                    disabled_pred: pred.clone(),
                    first_weekday,
                    disabled: false,
                    range_start: None,
                    range_end: None,
                    nav: NavMode::Both,
                    focus_handle: None,
                    on_commit: commit,
                    on_month_change: on_month_change.clone(),
                    on_focus_change: on_focus_change.clone(),
                    view_mode,
                    on_view_change: on_view_change_dp.clone(),
                });
                let mut element = picker_panel(&ctx.theme)
                    .child(core.into_any_element())
                    .into_any_element();
                if ctx.opacity < 0.999 {
                    element = div().opacity(ctx.opacity).child(element).into_any_element();
                }
                element
            },
        );

        let (text, is_placeholder) = match value {
            Some(date) => (gpui::SharedString::from(date.format_iso()), false),
            None => (self.placeholder.clone(), true),
        };
        let trigger = picker_trigger(
            self.id.clone(),
            &theme,
            self.open,
            self.disabled,
            text,
            is_placeholder,
            self.focus_handle.as_ref(),
            self.on_open_change.as_ref(),
        );
        let trigger = self.styles.apply_all(trigger, &theme, self.disabled);

        let semantic_handler =
            picker_semantic(self.open, self.disabled, self.on_open_change.clone());
        let mut a11y_info = self.accessibility.clone();
        a11y_info.expanded = Some(self.open && !self.disabled);
        a11y_info.disabled = self.disabled;
        if let Some(date) = value {
            a11y_info.value_text = Some(date.format_iso().into());
        }

        let layer = picker_layer(
            trigger.into_any_element(),
            builder,
            self.open,
            self.disabled,
            self.on_open_change.clone(),
            self.focus_handle.clone(),
            self.id.clone(),
            self.theme.clone(),
            "date-picker",
        );
        let comp_id = self.id.clone();
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let comp_theme = self.theme.clone();
        crate::accessibility::wrap_accessible_with_actions(
            crate::motion::wrap_config_motion_effect(
                layer,
                Some(&comp_id),
                motion_cfg,
                effect_cfg,
                comp_theme,
            ),
            a11y_info,
            self.focus_handle.clone(),
            semantic_handler,
        )
    }
}

// ---------------------------------------------------------------------------
// TimePicker
// ---------------------------------------------------------------------------

/// Reusable time-picker configuration (static data only; callbacks
/// and runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TimePickerConfig {
    /// Placeholder text shown with no value.
    pub placeholder: Option<&'static str>,
    /// Disabled state.
    pub disabled: Option<bool>,
    /// Show the seconds column.
    pub show_seconds: Option<bool>,
    /// Minute/second stepper increment (hours always step by 1).
    pub step: Option<u32>,
    /// Base + conditional styles.
    pub styles: StyleProps,
    /// Motion applied to the whole component (config-level).
    pub motion: Option<crate::motion::AnimationConfig>,
    /// Trigger for `motion`.
    pub motion_trigger: crate::motion::AnimationTrigger,
    /// Surface effect applied to the whole component.
    pub effect: Option<Box<crate::effects::EffectConfig>>,
    /// Accessibility defaults.
    pub accessibility: crate::accessibility::AccessibilityConfig,
    /// Custom visual variant style (merged under explicit styles).
    pub custom_variant: Option<crate::style::Style>,
}

impl TimePickerConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> TimePickerConfig {
        TimePickerConfig {
            placeholder: None,
            disabled: None,
            show_seconds: None,
            step: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set placeholder.
    #[must_use]
    pub const fn placeholder(mut self, value: &'static str) -> TimePickerConfig {
        self.placeholder = Some(value);
        self
    }

    /// Set disabled.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> TimePickerConfig {
        self.disabled = Some(value);
        self
    }

    /// Set whether the seconds column is shown.
    #[must_use]
    pub const fn show_seconds(mut self, value: bool) -> TimePickerConfig {
        self.show_seconds = Some(value);
        self
    }

    /// Set minute/second stepper increment.
    #[must_use]
    pub const fn step(mut self, value: u32) -> TimePickerConfig {
        self.step = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> TimePickerConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> TimePickerConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> TimePickerConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> TimePickerConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> TimePickerConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> TimePickerConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }

    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub const fn custom_variant(mut self, style: crate::style::Style) -> TimePickerConfig {
        self.custom_variant = Some(style);
        self
    }
}

/// Time picker: a trigger showing the formatted time (or a
/// placeholder) that opens a popover with +/- steppers per field
/// (hour, minute, and second when enabled). Stepping fires
/// `on_change` immediately; a Done button closes the popover.
///
/// Minimal:
///
/// ```rust
/// use plainui::prelude::*;
/// let alarm = TimePicker::new("alarm", Some(PlainTime::new(7, 30, 0).unwrap()))
///     .on_change(|_time, _w, _cx| {});
/// ```
pub struct TimePicker {
    id: ElementId,
    theme: Option<Theme>,
    value: Option<PlainTime>,
    handle: Option<TimePickerHandle>,
    placeholder: gpui::SharedString,
    open: bool,
    disabled: bool,
    show_seconds: bool,
    step: u32,
    focus_handle: Option<FocusHandle>,
    on_change: Option<TimeChangeHandler>,
    on_open_change: Option<PickerOpenHandler>,
    styles: StyleProps,
    accessibility: AccessibilityInfo,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
}

impl std::fmt::Debug for TimePicker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TimePicker")
            .field("value", &self.value)
            .field("open", &self.open)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl TimePicker {
    /// New picker with the controlled `value` (`None` = placeholder;
    /// steppers then start from midnight).
    #[must_use]
    pub fn new(id: impl Into<ElementId>, value: Option<PlainTime>) -> TimePicker {
        let mut picker = TimePicker {
            id: id.into(),
            theme: None,
            value,
            handle: None,
            placeholder: "Select a time…".into(),
            open: false,
            disabled: false,
            show_seconds: false,
            step: 1,
            focus_handle: None,
            on_change: None,
            on_open_change: None,
            styles: StyleProps::default(),
            accessibility: AccessibilityInfo::for_role(SemanticRole::ComboBox),
            motion: None,
            effect: None,
        };
        let defaults = crate::config::current().time_picker.clone();
        if let Some(placeholder) = defaults.placeholder {
            picker.placeholder = placeholder.into();
        }
        if let Some(v) = defaults.disabled {
            picker.disabled = v;
        }
        if let Some(v) = defaults.show_seconds {
            picker.show_seconds = v;
        }
        if let Some(v) = defaults.step {
            picker.step = v.max(1);
        }
        if let Some(motion) = defaults.motion {
            picker.motion = Some((motion, defaults.motion_trigger));
        }
        if let Some(effect) = defaults.effect {
            picker.effect = Some(*effect);
        }
        picker.config((*crate::config::current().time_picker).clone())
    }

    /// Uncontrolled picker backed by a shared [`TimePickerHandle`].
    #[must_use]
    pub fn uncontrolled(id: impl Into<ElementId>, handle: TimePickerHandle) -> TimePicker {
        let value = handle.get();
        TimePicker {
            handle: Some(handle),
            ..TimePicker::new(id, value)
        }
    }

    common_builders!(TimePicker);

    /// Apply a reusable [`TimePickerConfig`]: only set fields are applied;
    /// later builders override the config. Constructors auto-apply the
    /// active global/scoped config (precedence: built-in defaults →
    /// global/scoped config → explicit `.config(..)` → builders).
    #[must_use]
    pub fn config(mut self, config: TimePickerConfig) -> TimePicker {
        if let Some(v) = config.placeholder {
            self.placeholder = v.into();
        }
        if let Some(v) = config.disabled {
            self.disabled = v;
        }
        if let Some(v) = config.show_seconds {
            self.show_seconds = v;
        }
        if let Some(v) = config.step {
            self.step = v.max(1);
        }
        self.styles = self.styles.merge(config.styles);
        self.accessibility.merge_config(&config.accessibility);
        if let Some(custom) = config.custom_variant {
            self.styles.style = custom.merge(self.styles.style);
        }
        if let Some(motion) = config.motion {
            self.motion = Some((motion, config.motion_trigger));
        }
        if let Some(effect) = config.effect {
            self.effect = Some(*effect);
        }
        self
    }

    /// Placeholder shown with no value.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<gpui::SharedString>) -> TimePicker {
        self.placeholder = placeholder.into();
        self
    }

    /// Controlled open state.
    #[must_use]
    pub fn open(mut self, open: bool) -> TimePicker {
        self.open = open;
        self
    }

    /// Disabled state (trigger inert, popover cannot open).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> TimePicker {
        self.disabled = disabled;
        self
    }

    /// Show the seconds column (default false).
    #[must_use]
    pub fn show_seconds(mut self, show: bool) -> TimePicker {
        self.show_seconds = show;
        self
    }

    /// Minute/second stepper increment (default 1; hours always step by 1).
    #[must_use]
    pub fn step(mut self, step: u32) -> TimePicker {
        self.step = step.max(1);
        self
    }

    /// Focus handle for the trigger (tab focus + open keys).
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> TimePicker {
        self.focus_handle = Some(handle);
        self
    }

    /// Change handler (fires on every stepper activation).
    #[must_use]
    pub fn on_change(
        mut self,
        handler: impl Fn(PlainTime, &mut Window, &mut App) + 'static,
    ) -> TimePicker {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Open-state handler (controlled `open`).
    #[must_use]
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> TimePicker {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}

/// One stepper column (label, `+`, value, `-`) in the time popover.
///
/// Semantic coverage (verified, no handler added here): the
/// stepper fields are real `Button`s (`+`/`−`), which already
/// expose `Invoke` running the same `on_click` stepper handler
/// (`button_semantic_handler` in `button.rs`). The centre value
/// is a static text `div` — there is no `TextInput` entity or
/// editable field node, and `SetText`/`SetValue` have no clean
/// target: the steppers are precomputed `StepHandler`s over the
/// `current` snapshot, with no parse-and-commit path to reuse.
/// Wrapping the readout would invent a second commit path, so
/// it deliberately stays a plain (non-handler) text node.
#[allow(clippy::too_many_arguments)]
fn time_column(
    id: &ElementId,
    field: &str,
    label: &str,
    display: String,
    theme: &Theme,
    disabled: bool,
    on_inc: Option<StepHandler>,
    on_dec: Option<StepHandler>,
) -> AnyElement {
    let tokens = &theme.tokens;
    let step_button = |suffix: &str, glyph: &'static str, handler: Option<StepHandler>| {
        let mut button = crate::components::button::Button::with_id(
            (id.clone(), format!("{field}-{suffix}")),
            glyph,
        )
        .theme(theme.clone())
        .variant(crate::components::button::ButtonVariant::Ghost)
        .size(crate::components::button::ButtonSize::Sm)
        .disabled(disabled || handler.is_none());
        if let Some(handler) = handler {
            button = button.on_click(move |_event, window, cx| handler(window, cx));
        }
        button.into_any_element()
    };
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(tokens.spacing(1.0))
        .child(
            div()
                .typography_token(tokens, TextSize::Sm, Weight::Normal, LineHeight::Snug)
                .text_theme(theme, SemanticColor::MutedForeground)
                .child(label.to_string()),
        )
        .child(step_button("inc", "+", on_inc))
        .child(
            div()
                .w(tokens.spacing(12.0))
                .flex()
                .items_center()
                .justify_center()
                .typography_token(tokens, TextSize::Base, Weight::Normal, LineHeight::Snug)
                .text_theme(theme, SemanticColor::Foreground)
                .child(display),
        )
        .child(step_button("dec", "−", on_dec))
        .into_any_element()
}

impl IntoElement for TimePicker {
    type Element = AnyElement;

    #[allow(clippy::too_many_lines)] // trigger + popover time-list assembly in one pass
    fn into_element(self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let value = match &self.handle {
            Some(handle) => handle.get(),
            None => self.value,
        };
        let current = value.unwrap_or(PlainTime::MIDNIGHT);
        let show_seconds = self.show_seconds;
        let step = self.step.max(1);

        let handle_c = self.handle.clone();
        let user_change = self.on_change.clone();
        let pop_id = self.id.clone();
        let builder: crate::components::overlay_layer::OverlayContentBuilder =
            Rc::new(
                move |ctx: &crate::components::overlay_layer::LayerContext| {
                    let theme = &ctx.theme;
                    let tokens = &theme.tokens;
                    let make_step = |next: PlainTime| -> Option<StepHandler> {
                        if handle_c.is_none() && user_change.is_none() {
                            return None;
                        }
                        let handle_c = handle_c.clone();
                        let user_change = user_change.clone();
                        Some(Rc::new(move |window: &mut Window, cx: &mut App| {
                            if let Some(handle) = &handle_c {
                                handle.set(Some(next));
                            }
                            if let Some(handler) = &user_change {
                                handler(next, window, cx);
                            }
                            crate::motion::request_frame_coalesced(window);
                        }))
                    };
                    let hour_inc = PlainTime {
                        hour: (current.hour + 1) % 24,
                        ..current
                    };
                    let hour_dec = PlainTime {
                        hour: (current.hour + 23) % 24,
                        ..current
                    };
                    let minute_inc = PlainTime {
                        minute: (current.minute + step) % 60,
                        ..current
                    };
                    let minute_dec = PlainTime {
                        minute: (current.minute + 60 - step % 60) % 60,
                        ..current
                    };
                    let second_inc = PlainTime {
                        second: (current.second + step) % 60,
                        ..current
                    };
                    let second_dec = PlainTime {
                        second: (current.second + 60 - step % 60) % 60,
                        ..current
                    };

                    let mut row = div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(tokens.spacing(3.0))
                        .child(time_column(
                            &pop_id,
                            "hour",
                            "Hour",
                            format!("{:02}", current.hour),
                            theme,
                            false,
                            make_step(hour_inc),
                            make_step(hour_dec),
                        ))
                        .child(div().child(":"))
                        .child(time_column(
                            &pop_id,
                            "minute",
                            "Minute",
                            format!("{:02}", current.minute),
                            theme,
                            false,
                            make_step(minute_inc),
                            make_step(minute_dec),
                        ));
                    if show_seconds {
                        row = row.child(div().child(":")).child(time_column(
                            &pop_id,
                            "second",
                            "Second",
                            format!("{:02}", current.second),
                            theme,
                            false,
                            make_step(second_inc),
                            make_step(second_dec),
                        ));
                    }
                    let actions_done = ctx.actions.clone();
                    let done = crate::components::button::Button::with_id(
                        (pop_id.clone(), "done"),
                        "Done",
                    )
                    .theme(theme.clone())
                    .variant(crate::components::button::ButtonVariant::Solid)
                    .size(crate::components::button::ButtonSize::Sm)
                    .on_click(move |_event, window, cx| {
                        actions_done.close(window, cx, crate::overlay::DismissReason::Programmatic);
                    });
                    let mut element = picker_panel(theme)
                        .gap(tokens.spacing(3.0))
                        .child(row)
                        .child(div().flex().flex_row().justify_end().child(done))
                        .into_any_element();
                    if ctx.opacity < 0.999 {
                        element = div().opacity(ctx.opacity).child(element).into_any_element();
                    }
                    element
                },
            );

        let (text, is_placeholder) = match value {
            Some(time) => (
                gpui::SharedString::from(if show_seconds {
                    time.format_hms()
                } else {
                    time.format_hh_mm()
                }),
                false,
            ),
            None => (self.placeholder.clone(), true),
        };
        let trigger = picker_trigger(
            self.id.clone(),
            &theme,
            self.open,
            self.disabled,
            text,
            is_placeholder,
            self.focus_handle.as_ref(),
            self.on_open_change.as_ref(),
        );
        let trigger = self.styles.apply_all(trigger, &theme, self.disabled);

        let semantic_handler =
            picker_semantic(self.open, self.disabled, self.on_open_change.clone());
        let mut a11y_info = self.accessibility.clone();
        a11y_info.expanded = Some(self.open && !self.disabled);
        a11y_info.disabled = self.disabled;
        if let Some(time) = value {
            a11y_info.value_text = Some(
                (if show_seconds {
                    time.format_hms()
                } else {
                    time.format_hh_mm()
                })
                .into(),
            );
        }

        let layer = picker_layer(
            trigger.into_any_element(),
            builder,
            self.open,
            self.disabled,
            self.on_open_change.clone(),
            self.focus_handle.clone(),
            self.id.clone(),
            self.theme.clone(),
            "time-picker",
        );
        let comp_id = self.id.clone();
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let comp_theme = self.theme.clone();
        crate::accessibility::wrap_accessible_with_actions(
            crate::motion::wrap_config_motion_effect(
                layer,
                Some(&comp_id),
                motion_cfg,
                effect_cfg,
                comp_theme,
            ),
            a11y_info,
            self.focus_handle.clone(),
            semantic_handler,
        )
    }
}

// ---------------------------------------------------------------------------
// DateRangePicker
// ---------------------------------------------------------------------------

/// Reusable date-range-picker configuration (static data only;
/// callbacks and runtime state stay on the builder). Apply with
/// `.config(..)`: only set fields are applied, later builders
/// override the config.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DateRangePickerConfig {
    /// Placeholder text shown with no value and no pending start.
    pub placeholder: Option<&'static str>,
    /// Disabled state.
    pub disabled: Option<bool>,
    /// First column of the calendars' weekday headers.
    pub first_weekday: Option<Weekday>,
    /// Base + conditional styles.
    pub styles: StyleProps,
    /// Motion applied to the whole component (config-level).
    pub motion: Option<crate::motion::AnimationConfig>,
    /// Trigger for `motion`.
    pub motion_trigger: crate::motion::AnimationTrigger,
    /// Surface effect applied to the whole component.
    pub effect: Option<Box<crate::effects::EffectConfig>>,
    /// Accessibility defaults.
    pub accessibility: crate::accessibility::AccessibilityConfig,
    /// Custom visual variant style (merged under explicit styles).
    pub custom_variant: Option<crate::style::Style>,
}

impl DateRangePickerConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> DateRangePickerConfig {
        DateRangePickerConfig {
            placeholder: None,
            disabled: None,
            first_weekday: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set placeholder.
    #[must_use]
    pub const fn placeholder(mut self, value: &'static str) -> DateRangePickerConfig {
        self.placeholder = Some(value);
        self
    }

    /// Set disabled.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> DateRangePickerConfig {
        self.disabled = Some(value);
        self
    }

    /// Set first weekday column.
    #[must_use]
    pub const fn first_weekday(mut self, value: Weekday) -> DateRangePickerConfig {
        self.first_weekday = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> DateRangePickerConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> DateRangePickerConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> DateRangePickerConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> DateRangePickerConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> DateRangePickerConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> DateRangePickerConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }

    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub const fn custom_variant(mut self, style: crate::style::Style) -> DateRangePickerConfig {
        self.custom_variant = Some(style);
        self
    }
}

/// Date range picker: a trigger showing `start → end` (or a
/// placeholder) that opens a popover with two calendars side by
/// side. The first click sets the pending start, the second click
/// completes the range and fires `on_change`; clicking before the
/// pending start restarts the selection. Days between the endpoints
/// are range-highlighted. A Clear affordance fires `on_clear`.
///
/// Minimal:
///
/// ```rust
/// use plainui::prelude::*;
/// let trip = DateRangePicker::new("trip", None)
///     .placeholder("Select dates")
///     .on_change(|_range, _w, _cx| {});
/// ```
pub struct DateRangePicker {
    id: ElementId,
    theme: Option<Theme>,
    value: Option<(PlainDate, PlainDate)>,
    handle: Option<DateRangeHandle>,
    placeholder: gpui::SharedString,
    open: bool,
    disabled: bool,
    min_date: Option<PlainDate>,
    max_date: Option<PlainDate>,
    disabled_pred: Option<DisabledDatePredicate>,
    first_weekday: Weekday,
    month: Option<PlainDate>,
    focused_date: Option<PlainDate>,
    today: Option<PlainDate>,
    pending_start: Option<PlainDate>,
    focus_handle: Option<FocusHandle>,
    on_change: Option<DateRangeChangeHandler>,
    on_pending_start_change: Option<PendingStartHandler>,
    on_clear: Option<DateClearHandler>,
    on_open_change: Option<PickerOpenHandler>,
    on_month_change: Option<DateMonthChangeHandler>,
    on_focus_date_change: Option<DateFocusChangeHandler>,
    styles: StyleProps,
    accessibility: AccessibilityInfo,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
}

impl std::fmt::Debug for DateRangePicker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DateRangePicker")
            .field("value", &self.value)
            .field("pending_start", &self.pending_start)
            .field("open", &self.open)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl DateRangePicker {
    /// New picker with the controlled completed `value`.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, value: Option<(PlainDate, PlainDate)>) -> DateRangePicker {
        let mut picker = DateRangePicker {
            id: id.into(),
            theme: None,
            value,
            handle: None,
            placeholder: "Select dates…".into(),
            open: false,
            disabled: false,
            min_date: None,
            max_date: None,
            disabled_pred: None,
            first_weekday: Weekday::Monday,
            month: None,
            focused_date: None,
            today: None,
            pending_start: None,
            focus_handle: None,
            on_change: None,
            on_pending_start_change: None,
            on_clear: None,
            on_open_change: None,
            on_month_change: None,
            on_focus_date_change: None,
            styles: StyleProps::default(),
            accessibility: AccessibilityInfo::for_role(SemanticRole::ComboBox),
            motion: None,
            effect: None,
        };
        let defaults = crate::config::current().date_range_picker.clone();
        if let Some(placeholder) = defaults.placeholder {
            picker.placeholder = placeholder.into();
        }
        if let Some(v) = defaults.disabled {
            picker.disabled = v;
        }
        if let Some(v) = defaults.first_weekday {
            picker.first_weekday = v;
        }
        if let Some(motion) = defaults.motion {
            picker.motion = Some((motion, defaults.motion_trigger));
        }
        if let Some(effect) = defaults.effect {
            picker.effect = Some(*effect);
        }
        picker.config((*crate::config::current().date_range_picker).clone())
    }

    /// Uncontrolled picker backed by a shared [`DateRangeHandle`]:
    /// the completed range and the pending start write through the
    /// handle (handlers still fire when set); open state remains the
    /// controlled `open`/`on_open_change` props.
    #[must_use]
    pub fn uncontrolled(id: impl Into<ElementId>, handle: DateRangeHandle) -> DateRangePicker {
        let value = handle.get();
        DateRangePicker {
            handle: Some(handle),
            ..DateRangePicker::new(id, value)
        }
    }

    common_builders!(DateRangePicker);

    /// Apply a reusable [`DateRangePickerConfig`]: only set fields are
    /// applied; later builders override the config. Constructors
    /// auto-apply the active global/scoped config (precedence:
    /// built-in defaults → global/scoped config → explicit
    /// `.config(..)` → builders).
    #[must_use]
    pub fn config(mut self, config: DateRangePickerConfig) -> DateRangePicker {
        if let Some(v) = config.placeholder {
            self.placeholder = v.into();
        }
        if let Some(v) = config.disabled {
            self.disabled = v;
        }
        if let Some(v) = config.first_weekday {
            self.first_weekday = v;
        }
        self.styles = self.styles.merge(config.styles);
        self.accessibility.merge_config(&config.accessibility);
        if let Some(custom) = config.custom_variant {
            self.styles.style = custom.merge(self.styles.style);
        }
        if let Some(motion) = config.motion {
            self.motion = Some((motion, config.motion_trigger));
        }
        if let Some(effect) = config.effect {
            self.effect = Some(*effect);
        }
        self
    }

    /// Placeholder shown with no value and no pending start.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<gpui::SharedString>) -> DateRangePicker {
        self.placeholder = placeholder.into();
        self
    }

    /// Controlled open state.
    #[must_use]
    pub fn open(mut self, open: bool) -> DateRangePicker {
        self.open = open;
        self
    }

    /// Disabled state (trigger inert, popover cannot open).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> DateRangePicker {
        self.disabled = disabled;
        self
    }

    /// Earliest selectable date (inclusive).
    #[must_use]
    pub fn min_date(mut self, min: PlainDate) -> DateRangePicker {
        self.min_date = Some(min);
        self
    }

    /// Latest selectable date (inclusive).
    #[must_use]
    pub fn max_date(mut self, max: PlainDate) -> DateRangePicker {
        self.max_date = Some(max);
        self
    }

    /// Disable dates matching `predicate` (in addition to bounds).
    #[must_use]
    pub fn disable_where(
        mut self,
        predicate: impl Fn(PlainDate) -> bool + 'static,
    ) -> DateRangePicker {
        self.disabled_pred = Some(Rc::new(predicate));
        self
    }

    /// First column of the calendars' weekday headers (default Monday).
    #[must_use]
    pub fn first_weekday(mut self, weekday: Weekday) -> DateRangePicker {
        self.first_weekday = weekday;
        self
    }

    /// Viewed (left) month in the popover (any day of it); the right
    /// calendar shows the following month.
    #[must_use]
    pub fn month(mut self, month: PlainDate) -> DateRangePicker {
        self.month = Some(month.first_of_month());
        self
    }

    /// Focused date marker in the popover calendars.
    #[must_use]
    pub fn focused_date(mut self, date: PlainDate) -> DateRangePicker {
        self.focused_date = Some(date);
        self
    }

    /// Override "today".
    #[must_use]
    pub fn today(mut self, today: PlainDate) -> DateRangePicker {
        self.today = Some(today);
        self
    }

    /// Controlled pending (first-click) start date. In uncontrolled
    /// mode the pending start lives in the [`DateRangeHandle`].
    #[must_use]
    pub fn pending_start(mut self, pending: Option<PlainDate>) -> DateRangePicker {
        self.pending_start = pending;
        self
    }

    /// Focus handle for the trigger (tab focus + open keys).
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> DateRangePicker {
        self.focus_handle = Some(handle);
        self
    }

    /// Completion handler (fires once both endpoints are chosen, then
    /// closes the popover).
    #[must_use]
    pub fn on_change(
        mut self,
        handler: impl Fn((PlainDate, PlainDate), &mut Window, &mut App) + 'static,
    ) -> DateRangePicker {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Pending-start handler (first click, restart click, and
    /// completion/`None`).
    #[must_use]
    pub fn on_pending_start_change(
        mut self,
        handler: impl Fn(Option<PlainDate>, &mut Window, &mut App) + 'static,
    ) -> DateRangePicker {
        self.on_pending_start_change = Some(Rc::new(handler));
        self
    }

    /// Clear-affordance handler (the popover's Clear button).
    #[must_use]
    pub fn on_clear(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> DateRangePicker {
        self.on_clear = Some(Rc::new(handler));
        self
    }

    /// Open-state handler (controlled `open`).
    #[must_use]
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> DateRangePicker {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Viewed-month handler for the popover calendars.
    #[must_use]
    pub fn on_month_change(
        mut self,
        handler: impl Fn(PlainDate, &mut Window, &mut App) + 'static,
    ) -> DateRangePicker {
        self.on_month_change = Some(Rc::new(handler));
        self
    }

    /// Focused-date handler for the popover calendars.
    #[must_use]
    pub fn on_focus_date_change(
        mut self,
        handler: impl Fn(PlainDate, &mut Window, &mut App) + 'static,
    ) -> DateRangePicker {
        self.on_focus_date_change = Some(Rc::new(handler));
        self
    }
}

impl IntoElement for DateRangePicker {
    type Element = AnyElement;

    #[allow(clippy::too_many_lines)] // trigger + popover range-calendar assembly in one pass
    fn into_element(self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let today = self.today.unwrap_or_else(PlainDate::today);
        let (value, pending, month, focused) = if let Some(handle) = &self.handle {
            let state = handle.0.borrow();
            (
                state.value,
                state.pending_start,
                state.cal.month,
                state.cal.focused,
            )
        } else {
            let month = self
                .month
                .or_else(|| self.value.map(|(start, _end)| start.first_of_month()))
                .or_else(|| self.pending_start.map(PlainDate::first_of_month))
                .unwrap_or_else(|| today.first_of_month());
            let focused = self
                .focused_date
                .or(self.pending_start)
                .or_else(|| self.value.map(|(start, _end)| start))
                .unwrap_or(today);
            (self.value, self.pending_start, month, focused)
        };
        let focused = clamp_date(focused, self.min_date, self.max_date);
        let month = month.first_of_month();

        // Month/focus wrappers (uncontrolled handles write through).
        let range_handle = self.handle.clone();
        let on_month_change: Option<DateMonthChangeHandler> =
            match (&range_handle, &self.on_month_change) {
                (None, None) => None,
                (Some(h), user) => {
                    let h = h.clone();
                    let user = user.clone();
                    Some(Rc::new(move |m, window, cx| {
                        h.0.borrow_mut().cal.month = m.first_of_month();
                        if let Some(u) = &user {
                            u(m, window, cx);
                        }
                        crate::motion::request_frame_coalesced(window);
                    }))
                }
                (None, user) => user.clone(),
            };
        let on_focus_change: Option<DateFocusChangeHandler> =
            match (&range_handle, &self.on_focus_date_change) {
                (None, None) => None,
                (Some(h), user) => {
                    let h = h.clone();
                    let user = user.clone();
                    Some(Rc::new(move |date, window, cx| {
                        {
                            let mut state = h.0.borrow_mut();
                            state.cal.focused = date;
                            state.cal.month = date.first_of_month();
                        }
                        if let Some(u) = &user {
                            u(date, window, cx);
                        }
                        crate::motion::request_frame_coalesced(window);
                    }))
                }
                (None, user) => user.clone(),
            };

        let pop_id = self.id.clone();
        let left_id: ElementId = (pop_id.clone(), "cal-left").into();
        let right_id: ElementId = (pop_id.clone(), "cal-right").into();
        let min_date = self.min_date;
        let max_date = self.max_date;
        let pred = self.disabled_pred.clone();
        let first_weekday = self.first_weekday;
        let handle_c = self.handle.clone();
        let user_on_change = self.on_change.clone();
        let user_on_pending = self.on_pending_start_change.clone();
        let user_on_clear = self.on_clear.clone();
        let has_value = value.is_some();
        let has_pending = pending.is_some();
        let hint_text: gpui::SharedString = match (value, pending) {
            (Some((start, end)), _) => {
                format!("{} → {}", start.format_iso(), end.format_iso()).into()
            }
            (None, Some(start)) => format!("{} → …", start.format_iso()).into(),
            (None, None) => "Select the start date".into(),
        };
        let builder: crate::components::overlay_layer::OverlayContentBuilder = Rc::new(
            move |ctx: &crate::components::overlay_layer::LayerContext| {
                let theme = &ctx.theme;
                let tokens = &theme.tokens;
                let actions = ctx.actions.clone();

                // Range click logic shared by both calendars.
                let commit: DateSelectHandler = {
                    let handle_c = handle_c.clone();
                    let user_on_change = user_on_change.clone();
                    let user_on_pending = user_on_pending.clone();
                    let pending_snap = pending;
                    let actions = actions.clone();
                    Rc::new(move |date: PlainDate, window: &mut Window, cx: &mut App| {
                        let mut completed: Option<(PlainDate, PlainDate)> = None;
                        if let Some(handle) = &handle_c {
                            let mut state = handle.0.borrow_mut();
                            match state.pending_start {
                                Some(start) if date >= start => {
                                    state.value = Some((start, date));
                                    state.pending_start = None;
                                    completed = Some((start, date));
                                }
                                None | Some(_) => state.pending_start = Some(date),
                            }
                        } else {
                            match pending_snap {
                                Some(start) if date >= start => {
                                    completed = Some((start, date));
                                    if let Some(h) = &user_on_pending {
                                        h(None, window, cx);
                                    }
                                }
                                None | Some(_) => {
                                    if let Some(h) = &user_on_pending {
                                        h(Some(date), window, cx);
                                    }
                                }
                            }
                        }
                        if let Some(pair) = completed {
                            if let Some(h) = &user_on_change {
                                h(pair, window, cx);
                            }
                            actions.close(
                                window,
                                cx,
                                crate::overlay::DismissReason::ActionSelected,
                            );
                        } else {
                            crate::motion::request_frame_coalesced(window);
                        }
                    })
                };

                let range_start = pending.or_else(|| value.map(|(start, _end)| start));
                let range_end = match (pending, value) {
                    (None, Some((_start, end))) => Some(end),
                    _ => None,
                };
                let left = render_calendar(CalCore {
                    id: left_id.clone(),
                    theme: theme.clone(),
                    month,
                    selected: None,
                    focused,
                    today,
                    min_date,
                    max_date,
                    disabled_pred: pred.clone(),
                    first_weekday,
                    disabled: false,
                    range_start,
                    range_end,
                    nav: NavMode::PrevOnly,
                    focus_handle: None,
                    on_commit: Some(commit.clone()),
                    on_month_change: on_month_change.clone(),
                    on_focus_change: on_focus_change.clone(),
                    view_mode: CalendarView::Day,
                    on_view_change: None,
                });
                let right = render_calendar(CalCore {
                    id: right_id.clone(),
                    theme: theme.clone(),
                    month: month.add_months(1),
                    selected: None,
                    focused,
                    today,
                    min_date,
                    max_date,
                    disabled_pred: pred.clone(),
                    first_weekday,
                    disabled: false,
                    range_start,
                    range_end,
                    nav: NavMode::NextOnly,
                    focus_handle: None,
                    on_commit: Some(commit),
                    on_month_change: on_month_change.clone(),
                    on_focus_change: on_focus_change.clone(),
                    view_mode: CalendarView::Day,
                    on_view_change: None,
                });

                let mut panel = picker_panel(theme)
                    .gap(tokens.spacing(2.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(tokens.spacing(4.0))
                            .child(left.into_any_element())
                            .child(right.into_any_element()),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .typography_token(
                                        tokens,
                                        TextSize::Sm,
                                        Weight::Normal,
                                        LineHeight::Snug,
                                    )
                                    .text_theme(theme, SemanticColor::MutedForeground)
                                    .child(hint_text.clone()),
                            ),
                    );
                if has_value || has_pending {
                    let clear_handle = handle_c.clone();
                    let clear_user = user_on_clear.clone();
                    let clear = crate::components::button::Button::with_id(
                        (pop_id.clone(), "clear"),
                        "Clear",
                    )
                    .theme(theme.clone())
                    .variant(crate::components::button::ButtonVariant::Ghost)
                    .size(crate::components::button::ButtonSize::Sm)
                    .on_click(move |_event, window, cx| {
                        if let Some(handle) = &clear_handle {
                            let mut state = handle.0.borrow_mut();
                            state.value = None;
                            state.pending_start = None;
                        }
                        if let Some(h) = &clear_user {
                            h(window, cx);
                        }
                        crate::motion::request_frame_coalesced(window);
                    });
                    panel = panel.child(div().flex().flex_row().justify_end().child(clear));
                }
                let mut element = panel.into_any_element();
                if ctx.opacity < 0.999 {
                    element = div().opacity(ctx.opacity).child(element).into_any_element();
                }
                element
            },
        );

        let (text, is_placeholder) = match (value, pending) {
            (Some((start, end)), _) => (
                gpui::SharedString::from(format!("{} → {}", start.format_iso(), end.format_iso())),
                false,
            ),
            (None, Some(start)) => (
                gpui::SharedString::from(format!("{} → …", start.format_iso())),
                false,
            ),
            (None, None) => (self.placeholder.clone(), true),
        };
        let trigger = picker_trigger(
            self.id.clone(),
            &theme,
            self.open,
            self.disabled,
            text,
            is_placeholder,
            self.focus_handle.as_ref(),
            self.on_open_change.as_ref(),
        );
        let trigger = self.styles.apply_all(trigger, &theme, self.disabled);

        let semantic_handler =
            picker_semantic(self.open, self.disabled, self.on_open_change.clone());
        let mut a11y_info = self.accessibility.clone();
        a11y_info.expanded = Some(self.open && !self.disabled);
        a11y_info.disabled = self.disabled;
        if let Some((start, end)) = value {
            a11y_info.value_text =
                Some(format!("{} to {}", start.format_iso(), end.format_iso()).into());
        }

        let layer = picker_layer(
            trigger.into_any_element(),
            builder,
            self.open,
            self.disabled,
            self.on_open_change.clone(),
            self.focus_handle.clone(),
            self.id.clone(),
            self.theme.clone(),
            "date-range-picker",
        );
        let comp_id = self.id.clone();
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let comp_theme = self.theme.clone();
        crate::accessibility::wrap_accessible_with_actions(
            crate::motion::wrap_config_motion_effect(
                layer,
                Some(&comp_id),
                motion_cfg,
                effect_cfg,
                comp_theme,
            ),
            a11y_info,
            self.focus_handle.clone(),
            semantic_handler,
        )
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for CalendarConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for CalendarConfig {
    fn merged(self, other: CalendarConfig) -> CalendarConfig {
        CalendarConfig {
            disabled: other.disabled.or(self.disabled),
            first_weekday: other.first_weekday.or(self.first_weekday),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
            custom_variant: other.custom_variant.or(self.custom_variant),
            motion: other.motion.or(self.motion),
            motion_trigger: if other.motion.is_some() {
                other.motion_trigger
            } else {
                self.motion_trigger
            },
            effect: other.effect.or(self.effect),
        }
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for DatePickerConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for DatePickerConfig {
    fn merged(self, other: DatePickerConfig) -> DatePickerConfig {
        DatePickerConfig {
            placeholder: other.placeholder.or(self.placeholder),
            disabled: other.disabled.or(self.disabled),
            first_weekday: other.first_weekday.or(self.first_weekday),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
            custom_variant: other.custom_variant.or(self.custom_variant),
            motion: other.motion.or(self.motion),
            motion_trigger: if other.motion.is_some() {
                other.motion_trigger
            } else {
                self.motion_trigger
            },
            effect: other.effect.or(self.effect),
        }
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for TimePickerConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for TimePickerConfig {
    fn merged(self, other: TimePickerConfig) -> TimePickerConfig {
        TimePickerConfig {
            placeholder: other.placeholder.or(self.placeholder),
            disabled: other.disabled.or(self.disabled),
            show_seconds: other.show_seconds.or(self.show_seconds),
            step: other.step.or(self.step),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
            custom_variant: other.custom_variant.or(self.custom_variant),
            motion: other.motion.or(self.motion),
            motion_trigger: if other.motion.is_some() {
                other.motion_trigger
            } else {
                self.motion_trigger
            },
            effect: other.effect.or(self.effect),
        }
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for DateRangePickerConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for DateRangePickerConfig {
    fn merged(self, other: DateRangePickerConfig) -> DateRangePickerConfig {
        DateRangePickerConfig {
            placeholder: other.placeholder.or(self.placeholder),
            disabled: other.disabled.or(self.disabled),
            first_weekday: other.first_weekday.or(self.first_weekday),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
            custom_variant: other.custom_variant.or(self.custom_variant),
            motion: other.motion.or(self.motion),
            motion_trigger: if other.motion.is_some() {
                other.motion_trigger
            } else {
                self.motion_trigger
            },
            effect: other.effect.or(self.effect),
        }
    }
}
