use core::time::Duration;

use time::Time;

pub const SECONDS_IN_MINUTE: u32 = 60;
pub const SECONDS_IN_HOUR: u32 = SECONDS_IN_MINUTE * 60;
pub const SECONDS_IN_DAY: u32 = SECONDS_IN_HOUR * 24;

#[must_use]
pub const fn num_seconds_from_midnight(time: Time) -> u32 {
    time.hour() as u32 * SECONDS_IN_HOUR
        + time.minute() as u32 * SECONDS_IN_MINUTE
        + time.second() as u32
}

#[expect(clippy::cast_possible_truncation)]
#[must_use]
pub const fn minutes_from_midnight(time: Time) -> u16 {
    let minutes = num_seconds_from_midnight(time) / SECONDS_IN_MINUTE;
    minutes as u16
}

#[must_use]
pub const fn calc_hue(time: Time) -> u16 {
    let minutes_of_day = minutes_from_midnight(time);
    minutes_of_day.rem_euclid(360)
}

#[must_use]
pub const fn duration_until_next_full_minute(time: Time) -> Duration {
    let remaining_seconds = 59_u8.saturating_sub(time.second()) as u64;
    let remaining_nanos = 1_000_000_000_u32.saturating_sub(time.nanosecond());
    Duration::new(remaining_seconds, remaining_nanos)
}

#[must_use]
pub const fn duration_until_next_full_second(time: Time) -> Duration {
    let remaining_nanos = 1_000_000_000_u32.saturating_sub(time.nanosecond());
    Duration::new(0, remaining_nanos)
}

#[expect(clippy::missing_panics_doc)]
#[must_use]
pub fn duration_until(now: Time, target: Time) -> Duration {
    let mut delta = target - now;
    if delta.is_negative() {
        delta += const { time::Duration::days(1) };
    }

    Duration::new(
        delta
            .whole_seconds()
            .try_into()
            .expect("two times can only be up to a day apart so always positive"),
        delta
            .subsec_nanoseconds()
            .try_into()
            .expect("time::Duration should always return positive nanos"),
    )
}

#[test]
fn minutes_from_midnight_example() {
    assert_eq!(minutes_from_midnight(Time::from_hms(0, 30, 0).unwrap()), 30);
    assert_eq!(minutes_from_midnight(Time::from_hms(6, 0, 0).unwrap()), 360);
}

#[test]
fn hue_example() {
    assert_eq!(calc_hue(Time::from_hms(0, 30, 0).unwrap()), 30);
    assert_eq!(calc_hue(Time::from_hms(6, 0, 0).unwrap()), 0);
}

#[test]
fn duration_till_next_full_minute_example() {
    let time = Time::from_hms_milli(3, 13, 57, 500).unwrap();
    let remaining = duration_until_next_full_minute(time);
    assert_eq!(remaining, Duration::new(2, 500_000_000));
}

#[test]
fn duration_till_next_full_second_example() {
    let time = Time::from_hms_milli(3, 13, 57, 500).unwrap();
    let remaining = duration_until_next_full_second(time);
    assert_eq!(remaining, Duration::new(0, 500_000_000));
}

#[test]
fn duration_until_direct() {
    let until = duration_until(
        Time::from_hms(10, 30, 0).unwrap(),
        Time::from_hms(13, 37, 0).unwrap(),
    );
    let minutes = until.as_secs() / 60;
    #[cfg(feature = "std")]
    dbg!(until, minutes);
    assert_eq!(minutes, (3 * 60) + 7);
}

#[test]
fn duration_until_wraparound() {
    let until = duration_until(
        Time::from_hms(23, 45, 0).unwrap(),
        Time::from_hms(0, 15, 0).unwrap(),
    );
    let minutes = until.as_secs() / 60;
    #[cfg(feature = "std")]
    dbg!(until, minutes);
    assert_eq!(minutes, 30);
}

#[test]
fn duration_until_wraparound_millis() {
    let until = duration_until(
        Time::from_hms_milli(20, 15, 0, 20).unwrap(),
        Time::from_hms(20, 15, 0).unwrap(),
    );
    let total_minutes = until.as_secs() / 60;
    let hours = total_minutes / 60;
    let minutes = total_minutes % 60;
    #[cfg(feature = "std")]
    dbg!(until, hours, minutes);
    assert_eq!(hours, 23);
    assert_eq!(minutes, 59);
}

#[test]
fn duration_until_with_millis() {
    let until = duration_until(
        Time::from_hms_milli(13, 36, 58, 500).unwrap(),
        Time::from_hms(13, 37, 0).unwrap(),
    );
    assert_eq!(until, Duration::new(1, 500_000_000));
}
