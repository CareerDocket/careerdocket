use laravel::time::Timestamp;
use laravel::time::civil::{Date, DateTime};

/// Interprets a calendar date as the start of that day in the user's timezone.
pub fn start_of_day(date: Date, timezone: &str) -> laravel::Result<Timestamp> {
    at(date.at(0, 0, 0, 0), timezone)
}

/// Interprets a wall-clock time in the user's timezone, falling back to UTC for unknown zones.
pub fn at(datetime: DateTime, timezone: &str) -> laravel::Result<Timestamp> {
    let zoned = datetime.in_tz(timezone).or_else(|_| datetime.in_tz("UTC"))?;

    Ok(zoned.timestamp())
}

/// The calendar date of an instant in the user's timezone.
pub fn local_date(timestamp: Timestamp, timezone: &str) -> Date {
    timestamp
        .in_tz(timezone)
        .or_else(|_| timestamp.in_tz("UTC"))
        .map_or_else(|_| laravel::time::today(), |zoned| zoned.date())
}
