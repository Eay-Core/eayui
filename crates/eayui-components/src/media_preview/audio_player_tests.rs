use super::*;

#[test]
fn format_media_time_handles_minutes_and_hours() {
    assert_eq!(format_media_time(0.0), "00:00");
    assert_eq!(format_media_time(95.0), "01:35");
    assert_eq!(format_media_time(3661.0), "1:01:01");
}
