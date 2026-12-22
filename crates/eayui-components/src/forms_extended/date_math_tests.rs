use super::*;

#[test]
fn jalali_conversion_matches_known_dates_and_leap_years() {
    // #202: 1 Farvardin 1403 = 2024-03-20 (Wednesday -> Ch = index 4 in Sh..Jo)
    assert_eq!(jalali_to_gregorian(1403, 1, 1), (2024, 3, 20));
    assert_eq!(gregorian_to_jalali(2024, 3, 20), (1403, 1, 1));
    assert_eq!(persian_weekday_of_day(1403, 1, 1), 4);
    assert!(is_persian_leap_year(1403));
    assert_eq!(persian_days_in_month(1403, 12), 30);
    assert_eq!(jalali_to_gregorian(1403, 12, 30), (2025, 3, 20));

    // 1 Farvardin 1404 = 2025-03-21 (Friday -> Jo = index 6)
    assert_eq!(jalali_to_gregorian(1404, 1, 1), (2025, 3, 21));
    assert_eq!(gregorian_to_jalali(2025, 3, 21), (1404, 1, 1));
    assert_eq!(persian_weekday_of_day(1404, 1, 1), 6);
    assert!(!is_persian_leap_year(1404));
    assert_eq!(persian_days_in_month(1404, 12), 29);

    // 1 Farvardin 1405 = 2026-03-21 (Saturday -> Sh = index 0)
    assert_eq!(jalali_to_gregorian(1405, 1, 1), (2026, 3, 21));
    assert_eq!(persian_weekday_of_day(1405, 1, 1), 0);

    // 1399 was a leap year: 1 Farvardin 1399 = 2020-03-20, 30 Esfand 1399 = 2021-03-20
    assert!(is_persian_leap_year(1399));
    assert_eq!(jalali_to_gregorian(1399, 1, 1), (2020, 3, 20));
    assert_eq!(jalali_to_gregorian(1399, 12, 30), (2021, 3, 20));
    assert_eq!(jalali_to_gregorian(1400, 1, 1), (2021, 3, 21));

    // Round-trip across several years including leap boundaries.
    for jy in [1387, 1391, 1395, 1399, 1400, 1403, 1404, 1408] {
        for jm in 1..=12 {
            let last = persian_days_in_month(jy, jm);
            for jd in [1, 15, last] {
                let (gy, gm, gd) = jalali_to_gregorian(jy, jm, jd);
                assert_eq!(gregorian_to_jalali(gy, gm, gd), (jy, jm, jd));
            }
        }
    }

    // Persian week numbers use Persian month lengths (6 * 31 = 186 days before Mehr 1).
    assert_eq!(persian_week_of_year(1404, 1, 1), 1);
    assert!(persian_week_of_year(1404, 7, 1) >= 27);
    assert!(persian_week_of_year(1403, 12, 30) <= 53);
}

#[test]
fn add_days_is_constant_time_and_matches_known_dates() {
    assert_eq!(add_days(2024, 2, 28, 1), (2024, 2, 29));
    assert_eq!(add_days(2024, 2, 28, 2), (2024, 3, 1));
    assert_eq!(add_days(2025, 1, 1, -1), (2024, 12, 31));
    assert_eq!(add_days(2026, 1, 1, 365), (2027, 1, 1));
    // Extreme delta returns instantaneously without looping or panicking.
    let _ = add_days(2026, 1, 1, i32::MAX);
    let _ = add_days(2026, 1, 1, i32::MIN);
}

#[test]
fn parse_natural_date_handles_extreme_numbers_and_new_forms() {
    // #203: previously panicked or looped on extreme inputs.
    assert_eq!(parse_natural_date("in 2000000000 weeks", 2026, 3, 1), None);
    assert_eq!(parse_natural_date("in 2147483647 months", 2026, 3, 1), None);
    assert_eq!(parse_natural_date("-2147483648 days ago", 2026, 3, 1), None);
    assert_eq!(parse_natural_date("in 2147483647 days", 2026, 3, 1), None);
    assert_eq!(
        parse_natural_date("in 999999999999999999999 years", 2026, 3, 1),
        None
    );

    // Out of 1900..=2100 bounds return None.
    assert_eq!(parse_natural_date("tomorrow", 2100, 12, 31), None);
    assert_eq!(parse_natural_date("yesterday", 1900, 1, 1), None);

    // Newly supported forms.
    assert_eq!(
        parse_natural_date("5 march", 2026, 1, 10),
        Some((2026, 3, 5))
    );
    assert_eq!(
        parse_natural_date("5th mar 2027", 2026, 1, 10),
        Some((2027, 3, 5))
    );
    assert_eq!(
        parse_natural_date("12/31/2025", 2026, 1, 10),
        Some((2025, 12, 31))
    );
    assert_eq!(
        parse_natural_date("in 5 years", 2026, 3, 1),
        Some((2031, 3, 1))
    );
    // 2026-03-01 is Sunday (0); friday is +5 (2026-03-06), last friday is -2 (2026-02-27).
    assert_eq!(parse_natural_date("friday", 2026, 3, 1), Some((2026, 3, 6)));
    assert_eq!(
        parse_natural_date("last friday", 2026, 3, 1),
        Some((2026, 2, 27))
    );
}

#[test]
fn parse_natural_date_never_panics_on_random_strings() {
    let alphabet = b"abcdefghijklmnopqrstuvwxyz0123456789 -/,+:\t\n";
    let mut state: u64 = 0x5EED_C0DE_1234_5678;
    let mut next = || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        state
    };
    for _ in 0..600 {
        let len = (next() % 40) as usize;
        let mut s = String::with_capacity(len);
        for _ in 0..len {
            let idx = (next() as usize) % alphabet.len();
            s.push(alphabet[idx] as char);
        }
        if let Some((y, m, d)) = parse_natural_date(&s, 2026, 6, 15) {
            assert!((1900..=2100).contains(&y));
            assert!((1..=12).contains(&m));
            assert!((1..=days_in_month(y, m)).contains(&d));
        }
    }
}
