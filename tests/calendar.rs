use chrono::NaiveDate;
use express_todo::calendar::month_days;

#[test]
fn calendar_uses_a_monday_first_six_week_grid_including_leap_day() {
    let days = month_days(NaiveDate::from_ymd_opt(2028, 2, 15).unwrap());
    assert_eq!(days.len(), 42);
    assert_eq!(days[0], NaiveDate::from_ymd_opt(2028, 1, 31));
    assert_eq!(days[29], NaiveDate::from_ymd_opt(2028, 2, 29));
    assert_eq!(days[41], NaiveDate::from_ymd_opt(2028, 3, 12));
}
