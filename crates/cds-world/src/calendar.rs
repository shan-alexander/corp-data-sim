pub(crate) fn ymd(year: i32, month: u32, day: u32) -> String {
    format!("{year:04}-{month:02}-{day:02}")
}

pub(crate) fn add_days(iso: &str, mut days: u32) -> String {
    let mut year: i32 = iso[0..4].parse().unwrap_or(2026);
    let mut month: u32 = iso[5..7].parse().unwrap_or(1);
    let mut day: u32 = iso[8..10].parse().unwrap_or(1);
    while days > 0 {
        let room = days_in_month(year, month) - day;
        if days <= room {
            day += days;
            break;
        }
        days -= room + 1;
        day = 1;
        month += 1;
        if month > 12 {
            month = 1;
            year += 1;
        }
    }
    ymd(year, month, day)
}

pub(crate) fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap(year) => 29,
        2 => 28,
        _ => 30,
    }
}

fn is_leap(year: i32) -> bool {
    let div = |n| year % n == 0;
    div(4) && (!div(100) || div(400))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn due_dates_roll_forward_by_whole_days() {
        assert_eq!(add_days("2026-06-20", 12), "2026-07-02");
        assert_eq!(add_days("2026-06-20", 30), "2026-07-20");
        assert_eq!(add_days("2024-02-28", 1), "2024-02-29");
        assert_eq!(add_days("2025-02-28", 1), "2025-03-01");
    }
}
