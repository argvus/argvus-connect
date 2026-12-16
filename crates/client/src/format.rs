//! Human-readable sizes and times.

use chrono::{DateTime, Local, TimeZone};

const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];

/// `1536` → `1.5 KiB`. Binary units, as `du -h` and file managers show them.
pub fn format_bytes(bytes: u64) -> String {
  let mut value = bytes as f64;
  let mut unit = 0;
  while value >= 1024.0 && unit < UNITS.len() - 1 {
    value /= 1024.0;
    unit += 1;
  }
  if unit == 0 {
    format!("{bytes} B")
  } else {
    format!("{value:.1} {}", UNITS[unit])
  }
}

/// Local time of a Unix timestamp: `14:05` today, `2024-05-01 14:05` otherwise.
pub fn format_timestamp(unix_seconds: i64) -> String {
  format_timestamp_at(unix_seconds, Local::now())
}

fn format_timestamp_at<Zone: TimeZone>(unix_seconds: i64, now: DateTime<Zone>) -> String
where
  Zone::Offset: std::fmt::Display,
{
  let Some(time) = now.timezone().timestamp_opt(unix_seconds, 0).single() else {
    return unix_seconds.to_string();
  };
  if time.date_naive() == now.date_naive() {
    time.format("%H:%M").to_string()
  } else {
    time.format("%Y-%m-%d %H:%M").to_string()
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use chrono::Utc;

  #[test]
  fn formats_binary_sizes() {
    assert_eq!(format_bytes(0), "0 B");
    assert_eq!(format_bytes(1023), "1023 B");
    assert_eq!(format_bytes(1536), "1.5 KiB");
    assert_eq!(format_bytes(2 * 1024 * 1024 * 1024), "2.0 GiB");
  }

  #[test]
  fn shows_only_the_time_for_today() {
    let now = Utc
      .with_ymd_and_hms(2026, 12, 15, 18, 0, 0)
      .single()
      .expect("now");
    let earlier_today = Utc
      .with_ymd_and_hms(2026, 12, 15, 9, 30, 0)
      .single()
      .expect("time");
    let yesterday = Utc
      .with_ymd_and_hms(2026, 12, 14, 23, 5, 0)
      .single()
      .expect("time");
    assert_eq!(format_timestamp_at(earlier_today.timestamp(), now), "09:30");
    assert_eq!(
      format_timestamp_at(yesterday.timestamp(), now),
      "2026-12-14 23:05"
    );
  }
}
