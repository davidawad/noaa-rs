//! Relative date tokens for manifest example parameters.
//!
//! The token grammar matches the MISO crate's `resolve_relative_dates`:
//! `today` or `today-Nd`, resolved against a UTC day number. This crate has no
//! calendar dependency, so days are converted with the civil-from-days algorithm.

use crate::Error;
use serde_json::Value;
use std::time::{SystemTime, UNIX_EPOCH};

const SECONDS_PER_DAY: u64 = 86_400;
const TOKEN_PREFIX: &str = "today";

/// Return the current UTC day as days since 1970-01-01.
#[must_use]
pub fn today() -> i64 {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs());
    i64::try_from(seconds / SECONDS_PER_DAY).unwrap_or(i64::MAX)
}

/// Format a day number (days since 1970-01-01) as `YYYY-MM-DD`.
#[must_use]
pub fn format_days(days: i64) -> String {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

/// Replace `today` and `today-Nd` string values in a JSON object with dates.
///
/// Other values, including strings that do not start with `today`, are left
/// untouched. Non-object params are a no-op.
///
/// # Errors
/// Returns an error for a string starting with `today` that is not a valid
/// token.
pub fn resolve_relative_dates(params: &mut Value, today: i64) -> Result<(), Error> {
    let Some(object) = params.as_object_mut() else {
        return Ok(());
    };
    for value in object.values_mut() {
        let Some(token) = value.as_str() else {
            continue;
        };
        let Some(offset) = token.strip_prefix(TOKEN_PREFIX) else {
            continue;
        };
        let days_back = parse_days_back(offset)
            .ok_or_else(|| Error::message(format!("invalid relative date token: {token}")))?;
        *value = Value::String(format_days(today - days_back));
    }
    Ok(())
}

fn parse_days_back(offset: &str) -> Option<i64> {
    if offset.is_empty() {
        return Some(0);
    }
    offset
        .strip_prefix('-')?
        .strip_suffix('d')?
        .parse::<u32>()
        .ok()
        .map(i64::from)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const DEC_17_2026: i64 = 20_804;

    #[test]
    fn formats_known_days_including_leap_day() {
        assert_eq!(format_days(0), "1970-01-01");
        assert_eq!(format_days(19_782), "2024-02-29");
        assert_eq!(format_days(DEC_17_2026), "2026-12-17");
    }

    #[test]
    fn relative_tokens_resolve_against_the_given_day() {
        let mut params = json!({
            "startdate": "today-16d",
            "enddate": "today-14d",
            "now": "today",
            "limit": 2,
            "datasetid": "GHCND",
        });
        resolve_relative_dates(&mut params, DEC_17_2026).expect("tokens resolve");
        assert_eq!(params["startdate"], "2026-12-01");
        assert_eq!(params["enddate"], "2026-12-03");
        assert_eq!(params["now"], "2026-12-17");
        assert_eq!(params["limit"], 2);
        assert_eq!(params["datasetid"], "GHCND");
    }

    #[test]
    fn relative_tokens_cross_month_boundaries() {
        let mut params = json!({"d": "today-20d"});
        resolve_relative_dates(&mut params, DEC_17_2026 - 16).expect("token resolves");
        assert_eq!(params["d"], "2026-11-11");
    }

    #[test]
    fn malformed_tokens_are_rejected_and_plain_strings_pass() {
        for token in ["todayx", "today-d", "today--3d", "today+3d", "today-3"] {
            let mut params = json!({"d": token});
            assert!(
                resolve_relative_dates(&mut params, DEC_17_2026).is_err(),
                "{token} is rejected"
            );
        }
        let mut params = json!({"d": "yesterday", "e": ["today"]});
        resolve_relative_dates(&mut params, DEC_17_2026).expect("plain values pass");
        assert_eq!(params, json!({"d": "yesterday", "e": ["today"]}));
    }

    #[test]
    fn today_is_after_the_manifest_date() {
        assert!(today() >= DEC_17_2026, "clock is past 2026-12-17");
    }
}
