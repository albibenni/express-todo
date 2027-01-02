use chrono::{Datelike, Days, Months, NaiveDate};

pub fn month_days(date: NaiveDate) -> Vec<Option<NaiveDate>> {
    let first = date.with_day(1).expect("first day exists");
    let offset = i64::from(first.weekday().num_days_from_monday());
    (0..42).map(|i| shift_days(first, i - offset)).collect()
}

pub fn shift_days(date: NaiveDate, days: i64) -> Option<NaiveDate> {
    let shifted = if days < 0 {
        date.checked_sub_days(Days::new(days.unsigned_abs()))
    } else {
        date.checked_add_days(Days::new(days as u64))
    }?;
    (1..=9999).contains(&shifted.year()).then_some(shifted)
}

pub fn shift_months(date: NaiveDate, months: i32) -> Option<NaiveDate> {
    let shifted = if months < 0 {
        date.checked_sub_months(Months::new(months.unsigned_abs()))
    } else {
        date.checked_add_months(Months::new(months as u32))
    }?;
    (1..=9999).contains(&shifted.year()).then_some(shifted)
}
