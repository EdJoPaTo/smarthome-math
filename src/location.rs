use time::{OffsetDateTime, UtcDateTime, UtcOffset};

#[must_use]
pub fn get_sunrise_sunset(
    datetime: &OffsetDateTime,
    latitude: f64,
    longitude: f64,
    height: Option<f64>,
) -> Option<(OffsetDateTime, OffsetDateTime)> {
    let timestamp = datetime.unix_timestamp() * 1000;
    let times = suncalc::get_times(suncalc::Timestamp(timestamp), latitude, longitude, height);
    if times.sunrise.0 == 0 || times.sunset.0 == 0 {
        // Above polar circle.
        return None;
    }
    let sunrise = suncalc_timestamp_as_offset_datetime(times.sunrise, datetime.offset()).ok()?;
    let sunset = suncalc_timestamp_as_offset_datetime(times.sunset, datetime.offset()).ok()?;
    Some((sunrise, sunset))
}

/// Calculate the relative brightness of the given `NaiveDateTime` between 0.0 and 1.0
/// # Panics
/// Panics when the calculation result is not between 0.0 and 1.0 which indicates a code error.
#[expect(clippy::cast_precision_loss)]
#[must_use]
pub fn calc_relative_brightness_of_time(
    datetime: &OffsetDateTime,
    latitude: f64,
    longitude: f64,
    height: Option<f64>,
) -> f32 {
    let timestamp = datetime.unix_timestamp() * 1000;
    let times = suncalc::get_times(suncalc::Timestamp(timestamp), latitude, longitude, height);

    // let pos = suncalc::get_position(suncalc::Timestamp(timestamp), latitude, longitude);
    // dbg!(&pos.altitude);

    // let offset = UtcOffset::current_local_offset().expect("Should get local offset");
    // _ = dbg!(suncalc_timestamp_as_offset_datetime(times.dawn, offset));
    // _ = dbg!(suncalc_timestamp_as_offset_datetime(times.solar_noon, offset));
    // _ = dbg!(suncalc_timestamp_as_offset_datetime(times.dusk, offset));

    let begin = times.dawn.0;
    let end = times.dusk.0;
    let noon = times.solar_noon.0;

    if begin == 0 || end == 0 {
        // Above polar circle. Time of date is irrelevant as its either 24h or 0h
        let pos = suncalc::get_position(suncalc::Timestamp(timestamp), latitude, longitude);
        return if pos.altitude > 0.0 { 1.0 } else { 0.0 };
    }

    if timestamp < begin || timestamp > end {
        return 0.0;
    }

    let max_distance = (noon - begin) as f32;
    let current_distance = (noon - timestamp).abs() as f32;
    let relative_distance = current_distance / max_distance;
    let brightness_factor = 1.0 - (relative_distance.powi(3));
    assert!(
        (0.0..=1.0).contains(&brightness_factor),
        "brightness_factor is not between 0.0 and 1.0: {brightness_factor}",
    );
    brightness_factor
}

#[expect(clippy::missing_errors_doc)]
pub const fn suncalc_timestamp_as_datetime(
    timestamp: suncalc::Timestamp,
) -> Result<UtcDateTime, time::error::ComponentRange> {
    const NANOS_PER_MILLIS: i128 =
        time::convert::Nanosecond::per(time::convert::Millisecond) as i128;
    UtcDateTime::from_unix_timestamp_nanos(timestamp.0 as i128 * NANOS_PER_MILLIS)
}

#[expect(clippy::missing_errors_doc)]
pub const fn suncalc_timestamp_as_offset_datetime(
    timestamp: suncalc::Timestamp,
    offset: UtcOffset,
) -> Result<OffsetDateTime, time::error::ComponentRange> {
    match suncalc_timestamp_as_datetime(timestamp) {
        Ok(dt) => Ok(dt.to_offset(offset)),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
use time::Month;

#[track_caller]
#[cfg(test)]
fn dt(year: i32, month: Month, day: u8, hour: u8, minute: u8, offset_hours: i8) -> OffsetDateTime {
    OffsetDateTime::new_in_offset(
        time::Date::from_calendar_date(year, month, day).unwrap(),
        time::Time::from_hms(hour, minute, 0).unwrap(),
        UtcOffset::from_hms(offset_hours, 0, 0).unwrap(),
    )
}

#[test]
fn sunrise_sunset() {
    let datetime = dt(2021, Month::January, 1, 2, 0, 1);
    let (sunrise, sunset) = get_sunrise_sunset(&datetime, 53.5, 10.0, Some(5.0)).unwrap();

    #[cfg(feature = "std")]
    dbg!(sunrise, sunset);

    assert_eq!(datetime.date(), sunrise.date());
    assert_eq!(datetime.date(), sunset.date());

    assert_eq!(sunrise.hour(), 8);
    assert_eq!(sunrise.minute(), 36);
    assert_eq!(sunset.hour(), 16);
    assert_eq!(sunset.minute(), 12);
}

#[cfg(test)]
fn test_relative_brightness(datetime: OffsetDateTime, expected: f32) {
    let relative_brightness = calc_relative_brightness_of_time(&datetime, 53.5, 10.0, Some(5.0));
    #[cfg(feature = "std")]
    dbg!(datetime, relative_brightness);
    float_eq::assert_float_eq!(expected, relative_brightness, abs <= 0.05);
}

#[test]
fn brightness_of_night() {
    test_relative_brightness(dt(2021, Month::January, 1, 2, 0, 1), 0.0);
}

#[test]
fn brightness_of_dawn() {
    test_relative_brightness(dt(2023, Month::February, 17, 5, 36, 1), 0.0);
}
#[test]
fn brightness_of_sunrise() {
    test_relative_brightness(dt(2023, Month::February, 17, 7, 33, 1), 0.3);
}
#[test]
fn brightness_of_noon() {
    test_relative_brightness(dt(2023, Month::February, 17, 12, 32, 1), 1.0);
}
#[test]
fn brightness_of_summer_noon() {
    test_relative_brightness(dt(2024, Month::June, 20, 13, 22, 2), 1.0);
}
#[test]
fn brightness_of_winter_noon() {
    test_relative_brightness(dt(2022, Month::December, 21, 12, 19, 1), 1.0);
}
#[test]
fn brightness_of_sunset() {
    test_relative_brightness(dt(2023, Month::February, 17, 17, 32, 1), 0.3);
}
#[test]
fn brightness_of_dusk() {
    test_relative_brightness(dt(2023, Month::February, 17, 19, 29, 1), 0.0);
}
