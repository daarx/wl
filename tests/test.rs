use chrono::{Days, Local, NaiveDate};
use wl::Entry;

#[cfg(test)]
fn test_average_interval_two_entries() {
    let input = vec![
        Entry {
            date: get_date_days_from_now(0),
        },
        Entry {
            date: get_date_days_from_now(-1),
        },
    ];

    let average_interval = wl::get_average_interval(&input).unwrap();

    assert_eq!(1.0, average_interval);
}

fn get_date_days_from_now(days: i64) -> NaiveDate {
    let now = Local::now().date_naive();
    let days_delta = Days::new(days.abs() as u64);

    if days >= 0 {
        now.checked_add_days(days_delta).unwrap()
    } else {
        now.checked_sub_days(days_delta).unwrap()
    }
}
