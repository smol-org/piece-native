use std::{fmt, rc::Rc};

use gpui::{
    App, ElementId, Entity, FocusHandle, IntoElement, RenderOnce, SharedString, Styled, Window,
    div, prelude::*, px,
};

use crate::{
    components::{Button, ChangeHandler, focus_ring, shows_focus, use_focus},
    icon::IconName,
    motion::child_id,
    theme::{ActiveTheme, Size, TEXT_SM, TEXT_XS, Variant, radius},
    util::{h_flex, v_flex},
};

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
const WEEKDAYS: [&str; 7] = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];

/// A calendar day, without a time or time zone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year: i32,
    month: u8,
    day: u8,
}

impl Date {
    /// `None` for a day that doesn't exist, like February 30.
    pub fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        ((1..=12).contains(&month) && day >= 1 && day <= days_in_month(year, month))
            .then_some(Self { year, month, day })
    }

    /// Today in the system's time zone.
    pub fn today() -> Self {
        let now = jiff::Zoned::now();
        // jiff's year, month and day are always in range for these types.
        Self {
            year: i32::from(now.year()),
            month: now.month() as u8,
            day: now.day() as u8,
        }
    }

    pub fn year(self) -> i32 {
        self.year
    }

    pub fn month(self) -> u8 {
        self.month
    }

    pub fn day(self) -> u8 {
        self.day
    }

    /// 0 for Monday through 6 for Sunday.
    pub fn weekday(self) -> u8 {
        // 1970-01-01 was a Thursday.
        (self.to_days() + 3).rem_euclid(7) as u8
    }

    pub fn add_days(self, days: i64) -> Self {
        Self::from_days(self.to_days() + days)
    }

    /// Moves by whole months, keeping the day where the month has it and the last day otherwise.
    pub fn add_months(self, months: i32) -> Self {
        let index = self.year * 12 + i32::from(self.month) - 1 + months;
        let (year, month) = (index.div_euclid(12), (index.rem_euclid(12) + 1) as u8);
        Self {
            year,
            month,
            day: self.day.min(days_in_month(year, month)),
        }
    }

    pub fn first_of_month(self) -> Self {
        Self { day: 1, ..self }
    }

    // Days since 1970-01-01, from Howard Hinnant's civil calendar algorithms.
    fn to_days(self) -> i64 {
        let year = i64::from(self.year) - i64::from(self.month <= 2);
        let era = year.div_euclid(400);
        let year_of_era = year - era * 400;
        let month = i64::from(self.month);
        let day_of_year =
            (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + i64::from(self.day) - 1;
        let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
        era * 146_097 + day_of_era - 719_468
    }

    fn from_days(days: i64) -> Self {
        let days = days + 719_468;
        let era = days.div_euclid(146_097);
        let day_of_era = days - era * 146_097;
        let year_of_era =
            (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let shifted_month = (5 * day_of_year + 2) / 153;
        let day = (day_of_year - (153 * shifted_month + 2) / 5 + 1) as u8;
        let month = if shifted_month < 10 {
            shifted_month + 3
        } else {
            shifted_month - 9
        } as u8;
        let year = (year_of_era + era * 400 + i64::from(month <= 2)) as i32;
        Self { year, month, day }
    }
}

/// ISO 8601, like 2026-12-12.
impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

fn is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

pub fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        2 if is_leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// A month grid to pick a day from. Weeks start on Monday. The arrow keys move between days,
/// Page Up and Page Down between months, and Enter picks.
#[derive(IntoElement)]
pub struct Calendar {
    id: ElementId,
    selected: Option<Date>,
    today: Option<Date>,
    min: Option<Date>,
    max: Option<Date>,
    focus: Option<FocusHandle>,
    on_change: Option<ChangeHandler<Date>>,
}

impl Calendar {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            selected: None,
            today: None,
            min: None,
            max: None,
            focus: None,
            on_change: None,
        }
    }

    pub fn selected(mut self, date: Option<Date>) -> Self {
        self.selected = date;
        self
    }

    /// The day marked as today. Defaults to `Date::today()`, in the system's time zone.
    pub fn today(mut self, date: Date) -> Self {
        self.today = Some(date);
        self
    }

    pub fn min(mut self, date: Date) -> Self {
        self.min = Some(date);
        self
    }

    pub fn max(mut self, date: Date) -> Self {
        self.max = Some(date);
        self
    }

    pub fn on_change(mut self, handler: impl Fn(&Date, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Lets a date picker hand the grid the focus its popup opens with.
    pub(crate) fn focus_handle(mut self, focus: FocusHandle) -> Self {
        self.focus = Some(focus);
        self
    }
}

/// The month on show and the day the keyboard is on.
struct View {
    month: Date,
    cursor: Date,
}

impl RenderOnce for Calendar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let today = self.today.unwrap_or_else(Date::today);
        let start = self.selected.unwrap_or(today);
        let view: Entity<View> =
            window.use_keyed_state(child_id(&self.id, "view"), cx, |_, _| View {
                month: start.first_of_month(),
                cursor: start,
            });
        let focus = match self.focus.clone() {
            Some(focus) => focus,
            None => use_focus(&self.id, window, cx),
        };
        let keyboard = shows_focus(&focus, window);
        let (month, cursor) = {
            let view = view.read(cx);
            (view.month, view.cursor)
        };
        let (min, max) = (self.min, self.max);
        let allowed = move |date: Date| {
            min.is_none_or(|min| date >= min) && max.is_none_or(|max| date <= max)
        };

        let theme = cx.theme();
        let (foreground, muted, subtle, primary, on_primary, hover) = (
            theme.colors.foreground,
            theme.muted(),
            theme.subtle(),
            theme.colors.primary,
            theme.colors.primary_foreground,
            theme.hover(),
        );
        let ring = focus_ring(cx);

        // Six weeks always, so the grid doesn't change height between months.
        let lead = i64::from(month.weekday());
        let first_cell = month.add_days(-lead);
        let cells = (0..42).map(|ix| {
            let date = first_cell.add_days(ix);
            let in_month = date.month() == month.month();
            let is_selected = self.selected == Some(date);
            let is_today = date == today;
            let enabled = allowed(date);
            let is_cursor = keyboard && date == cursor;
            let (pick_view, on_change) = (view.clone(), self.on_change.clone());
            div()
                .id(("day", ix as usize))
                .size(px(32.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .text_size(TEXT_SM)
                .text_color(if is_selected {
                    on_primary
                } else if is_today {
                    primary
                } else if in_month {
                    foreground
                } else {
                    subtle
                })
                .when(is_today, |this| {
                    this.font_weight(gpui::FontWeight::SEMIBOLD)
                })
                .when(is_selected, |this| this.bg(primary))
                .when(is_cursor, |this| this.shadow(vec![ring.clone()]))
                .when(!enabled, |this| this.opacity(0.3))
                .when(enabled, |this| {
                    this.cursor_pointer()
                        .when(!is_selected, |this| this.hover(|style| style.bg(hover)))
                        .on_click(move |_, window, cx| {
                            pick_view.update(cx, |view, cx| {
                                view.cursor = date;
                                view.month = date.first_of_month();
                                cx.notify();
                            });
                            if let Some(on_change) = on_change.as_ref() {
                                on_change(&date, window, cx);
                            }
                        })
                })
                .role(gpui::accesskit::Role::Button)
                .aria_label(SharedString::from(date.to_string()))
                .child(date.day().to_string())
        });
        let rows = (0..6).map(|_| h_flex().gap(px(2.))).collect::<Vec<_>>();
        let mut cells = cells;
        let rows: Vec<_> = rows
            .into_iter()
            .map(|row| row.children(cells.by_ref().take(7)))
            .collect();

        let shift = |months: i32| {
            let view = view.clone();
            move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
                view.update(cx, |view, cx| {
                    view.month = view.month.add_months(months);
                    view.cursor = view.cursor.add_months(months);
                    cx.notify();
                })
            }
        };
        let (key_view, key_change) = (view.clone(), self.on_change.clone());

        v_flex()
            .id(self.id.clone())
            .w_full()
            .gap(px(8.))
            .text_color(foreground)
            .child(
                h_flex()
                    .justify_between()
                    .child(
                        Button::icon_only(
                            child_id(&self.id, "previous"),
                            IconName::ChevronLeft,
                            "Previous month",
                        )
                        .size(Size::Sm)
                        .variant(Variant::Ghost)
                        .on_click(shift(-1)),
                    )
                    .child(
                        div()
                            .text_size(TEXT_SM)
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child(format!(
                                "{} {}",
                                MONTHS[usize::from(month.month() - 1)],
                                month.year()
                            )),
                    )
                    .child(
                        Button::icon_only(
                            child_id(&self.id, "next"),
                            IconName::ChevronRight,
                            "Next month",
                        )
                        .size(Size::Sm)
                        .variant(Variant::Ghost)
                        .on_click(shift(1)),
                    ),
            )
            .child(
                v_flex()
                    .id(child_id(&self.id, "grid"))
                    .gap(px(2.))
                    .rounded(radius::MD)
                    .track_focus(&focus)
                    .role(gpui::accesskit::Role::Grid)
                    .on_key_down(move |event, window, cx| {
                        let key = event.keystroke.key.as_str();
                        let current = key_view.read(cx).cursor;
                        let moved = match key {
                            "left" => Some(current.add_days(-1)),
                            "right" => Some(current.add_days(1)),
                            "up" => Some(current.add_days(-7)),
                            "down" => Some(current.add_days(7)),
                            "pageup" => Some(current.add_months(-1)),
                            "pagedown" => Some(current.add_months(1)),
                            "enter" | "space" => {
                                if allowed(current)
                                    && let Some(on_change) = key_change.as_ref()
                                {
                                    on_change(&current, window, cx);
                                }
                                cx.stop_propagation();
                                return;
                            }
                            _ => None,
                        };
                        if let Some(next) = moved {
                            cx.stop_propagation();
                            key_view.update(cx, |view, cx| {
                                view.cursor = next;
                                view.month = next.first_of_month();
                                cx.notify();
                            });
                        }
                    })
                    .child(h_flex().gap(px(2.)).children(WEEKDAYS.iter().map(|day| {
                        div()
                            .w(px(32.))
                            .flex()
                            .justify_center()
                            .text_size(TEXT_XS)
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .text_color(muted)
                            .child(*day)
                    })))
                    .children(rows),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(year: i32, month: u8, day: u8) -> Date {
        Date::new(year, month, day).unwrap()
    }

    #[test]
    fn new_rejects_days_that_dont_exist() {
        assert!(Date::new(2025, 2, 29).is_none());
        assert!(Date::new(2024, 2, 29).is_some());
        assert!(Date::new(1900, 2, 29).is_none());
        assert!(Date::new(2000, 2, 29).is_some());
        assert!(Date::new(2026, 4, 31).is_none());
        assert!(Date::new(2026, 0, 1).is_none());
        assert!(Date::new(2026, 13, 1).is_none());
        assert!(Date::new(2026, 1, 0).is_none());
    }

    #[test]
    fn add_days_crosses_months_years_and_leap_days() {
        assert_eq!(date(2026, 12, 31).add_days(1), date(2027, 1, 1));
        assert_eq!(date(2024, 2, 28).add_days(1), date(2024, 2, 29));
        assert_eq!(date(2024, 3, 1).add_days(-1), date(2024, 2, 29));
        assert_eq!(date(1970, 1, 1).add_days(-1), date(1969, 12, 31));
        assert_eq!(date(2026, 12, 18).add_days(0), date(2026, 12, 18));
    }

    #[test]
    fn add_months_clamps_to_the_last_day() {
        assert_eq!(date(2026, 1, 31).add_months(1), date(2026, 2, 28));
        assert_eq!(date(2024, 1, 31).add_months(1), date(2024, 2, 29));
        assert_eq!(date(2026, 3, 31).add_months(-1), date(2026, 2, 28));
        assert_eq!(date(2026, 11, 15).add_months(2), date(2027, 1, 15));
        assert_eq!(date(2026, 1, 15).add_months(-13), date(2024, 12, 15));
    }

    #[test]
    fn matches_jiff_over_a_wide_range() {
        let mut ours = date(1800, 1, 1);
        let mut theirs = jiff::civil::date(1800, 1, 1);
        while ours.year() < 2300 {
            assert_eq!(
                (ours.year(), ours.month(), ours.day()),
                (
                    i32::from(theirs.year()),
                    theirs.month() as u8,
                    theirs.day() as u8
                )
            );
            assert_eq!(
                ours.weekday(),
                theirs.weekday().to_monday_zero_offset() as u8
            );
            ours = ours.add_days(1);
            theirs = theirs.tomorrow().unwrap();
        }
    }

    #[test]
    fn displays_as_iso_8601() {
        assert_eq!(date(2026, 3, 7).to_string(), "2026-03-07");
        assert_eq!(date(987, 12, 1).to_string(), "0987-12-01");
    }
}
