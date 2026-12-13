//! Date e ore in UTC senza dipendenze esterne.

use std::time::{SystemTime, UNIX_EPOCH};

/// Secondi trascorsi dal 1° gennaio 1970 in UTC.
pub fn now_unix() -> i64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(d) => i64::try_from(d.as_secs()).unwrap_or(i64::MAX),
        Err(e) => -i64::try_from(e.duration().as_secs()).unwrap_or(i64::MAX),
    }
}

/// Data civile (anno, mese, giorno) di un giorno contato dal 1970-01-01.
///
/// Algoritmo `civil_from_days` di Howard Hinnant.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    // d è in 1..=31 e m in 1..=12, quindi le conversioni non perdono nulla.
    (y, m as u32, d as u32)
}

/// Data `AAAA-MM-GG` in UTC.
pub fn date_utc(unix: i64) -> String {
    let (y, m, d) = civil_from_days(unix.div_euclid(86_400));
    format!("{y:04}-{m:02}-{d:02}")
}

/// Data e ora in formato RFC 3339 in UTC, es. `2026-12-12T15:02:00Z`.
pub fn rfc3339_utc(unix: i64) -> String {
    let secs = unix.rem_euclid(86_400);
    format!(
        "{}T{:02}:{:02}:{:02}Z",
        date_utc(unix),
        secs / 3_600,
        (secs % 3_600) / 60,
        secs % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epoca() {
        assert_eq!(rfc3339_utc(0), "1970-01-01T00:00:00Z");
    }

    #[test]
    fn date_note() {
        // 2026-12-12T15:02:00Z
        assert_eq!(rfc3339_utc(1_797_087_720), "2026-12-12T15:02:00Z");
        // 29 febbraio di un anno bisestile
        assert_eq!(date_utc(951_782_400), "2000-02-29");
        // prima del 1970
        assert_eq!(date_utc(-86_400), "1969-12-31");
    }
}
