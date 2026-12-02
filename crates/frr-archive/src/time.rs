//! UTC milliseconds (D9 §32.4 `UtcMillis`) and the `YYYY-MM-DDTHH:MM:SS[.mmm]Z`
//! form used on the command line and in attestations.

use std::time::{SystemTime, UNIX_EPOCH};

/// Milliseconds since the Unix epoch, now.
pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (
        if m <= 2 {
            yoe + era * 400 + 1
        } else {
            yoe + era * 400
        },
        m,
        d,
    )
}

/// Parse `YYYY-MM-DDTHH:MM:SSZ` or `YYYY-MM-DDTHH:MM:SS.mmmZ`.
///
/// These are ordinary POSIX timestamps with a four-digit proleptic Gregorian
/// year. Invalid dates, signed or unpadded fields and leap-second labels are
/// refused: silently normalizing them would change an attested custody time or
/// an archive cutoff. No leap-second conversion policy is supplied here.
pub fn parse_utc(s: &str) -> Option<i64> {
    let bytes = s.as_bytes();
    if !matches!(bytes.len(), 20 | 24)
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || bytes[10] != b'T'
        || bytes[13] != b':'
        || bytes[16] != b':'
        || bytes.last() != Some(&b'Z')
    {
        return None;
    }
    // Work on byte slices so malformed Unicode cannot panic at a UTF-8 index.
    let digits = |field: &[u8]| {
        field.iter().try_fold(0_i64, |value, byte| {
            byte.is_ascii_digit()
                .then(|| value * 10 + i64::from(byte - b'0'))
        })
    };
    let y = digits(&bytes[..4])?;
    let mo = digits(&bytes[5..7])?;
    let da = digits(&bytes[8..10])?;
    let h = digits(&bytes[11..13])?;
    let mi = digits(&bytes[14..16])?;
    let se = digits(&bytes[17..19])?;
    let ms = if bytes.len() == 24 {
        if bytes[19] != b'.' {
            return None;
        }
        digits(&bytes[20..23])?
    } else {
        0
    };
    let leap_year = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let days_in_month = match mo {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap_year => 29,
        2 => 28,
        _ => return None,
    };
    if !(1..=days_in_month).contains(&da) || h >= 24 || mi >= 60 || se >= 60 {
        return None;
    }
    days_from_civil(y, mo, da)
        .checked_mul(24)?
        .checked_add(h)?
        .checked_mul(60)?
        .checked_add(mi)?
        .checked_mul(60_000)?
        .checked_add(se.checked_mul(1000)?)?
        .checked_add(ms)
}

/// Format milliseconds as `YYYY-MM-DDTHH:MM:SS.mmmZ`.
pub fn format_utc(ms: i64) -> String {
    let (days, rem) = (ms.div_euclid(86_400_000), ms.rem_euclid(86_400_000));
    let (y, m, d) = civil_from_days(days);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{:03}Z",
        rem / 3_600_000,
        rem / 60_000 % 60,
        rem / 1000 % 60,
        rem % 1000
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_known_values() {
        assert_eq!(parse_utc("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(parse_utc("2026-11-30T03:04:31Z"), Some(1_796_007_871_000));
        assert_eq!(format_utc(1_796_007_871_000), "2026-11-30T03:04:31.000Z");
        let t = parse_utc("2027-01-01T00:00:00.250Z").unwrap();
        assert_eq!(format_utc(t), "2027-01-01T00:00:00.250Z");
        assert_eq!(parse_utc("2026-13-01T00:00:00Z"), None);
        assert_eq!(parse_utc("2026-11-30 03:04:31"), None);
    }

    #[test]
    fn custody_dates_obey_the_gregorian_calendar() {
        eprintln!(
            "checking month lengths and the 4/100/400 leap-year rule without date normalization"
        );
        for invalid in [
            "2027-02-29T00:00:00Z",
            "2028-02-30T00:00:00Z",
            "2026-02-31T00:00:00Z",
            "2026-04-31T00:00:00Z",
            "1900-02-29T00:00:00Z",
            "2100-02-29T00:00:00Z",
            "2026-00-01T00:00:00Z",
            "2026-13-01T00:00:00Z",
            "2026-01-00T00:00:00Z",
            "2026-01-32T00:00:00Z",
        ] {
            assert_eq!(parse_utc(invalid), None, "invalid custody date {invalid}");
        }
        for valid in [
            "0000-02-29T00:00:00.000Z",
            "2000-02-29T00:00:00.000Z",
            "2028-02-29T00:00:00.000Z",
            "2026-04-30T23:59:59.999Z",
            "9999-12-31T23:59:59.999Z",
        ] {
            let timestamp = parse_utc(valid).expect("valid Gregorian timestamp");
            assert_eq!(format_utc(timestamp), valid);
        }
        assert_eq!(parse_utc("1969-12-31T23:59:59.999Z"), Some(-1));
        assert_eq!(parse_utc("2000-02-29T00:00:00Z"), Some(951_782_400_000));
    }

    #[test]
    fn timestamp_fields_have_one_unsigned_fixed_width_spelling() {
        eprintln!(
            "checking signs, unpadded fields, fractional precision, separators and Unicode are refused"
        );
        for invalid in [
            "2026-11-30T-1:00:00Z",
            "2026-11-30T00:-1:00Z",
            "2026-11-30T00:00:-1Z",
            "2026-11-30T00:00:00.-01Z",
            "2026-11-30T00:00:00.+01Z",
            "+2026-11-30T00:00:00Z",
            "2026-1-30T00:00:00Z",
            "2026-11-3T00:00:00Z",
            "2026-11-30T0:00:00Z",
            "2026-11-30T00:0:00Z",
            "2026-11-30T00:00:0Z",
            "2026-11-30T00:00:00.1Z",
            "2026-11-30T00:00:00.12Z",
            "2026-11-30T00:00:00.1234Z",
            "2026-11-30T00:00:00,123Z",
            "2026/11-30T00:00:00Z",
            "2026-11-30t00:00:00Z",
            "2026-11-30T00:00:00z",
            "2026-11-30T00:00:00Z\n",
            "2026-11-30T00:00:00+00:00",
            "2026-11-30T00:00:éZ",
            "2026-11-30T00:00:00.é0Z",
        ] {
            assert_eq!(
                parse_utc(invalid),
                None,
                "noncanonical timestamp {invalid:?}"
            );
        }
        assert_eq!(parse_utc("1970-01-01T00:00:00.001Z"), Some(1));
        assert_eq!(parse_utc("1970-01-01T00:00:00.999Z"), Some(999));
    }

    #[test]
    fn time_overflow_and_unregistered_leap_labels_are_refused() {
        eprintln!(
            "checking oversized years, out-of-range times and leap labels cannot wrap a custody cutoff"
        );
        for invalid in [
            "2026-11-30T24:00:00Z",
            "2026-11-30T00:60:00Z",
            "2026-11-30T00:00:61Z",
            "2016-12-31T23:59:60Z",
            "2026-11-30T12:00:60Z",
            "10000-01-01T00:00:00Z",
            "9223372036854775807-01-01T00:00:00Z",
            "9223372036854775808-01-01T00:00:00Z",
            "-9223372036854775808-01-01T00:00:00Z",
        ] {
            assert_eq!(
                parse_utc(invalid),
                None,
                "unrepresentable timestamp {invalid}"
            );
        }
    }
}
