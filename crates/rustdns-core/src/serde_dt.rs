//! Times are stored in UTC. The API shows them and reads them as Beijing time
//! without an offset. RFC 3339 input keeps the offset it carries.
use chrono::{DateTime, Duration, NaiveDateTime, Utc};
use serde::{Deserialize, Deserializer, Serializer};

const RUOYI_FMT: &str = "%Y-%m-%d %H:%M:%S";
/// Beijing has no daylight saving time.
pub const BEIJING: Duration = Duration::hours(8);

/// Beijing text for a UTC value.
pub fn beijing(utc: NaiveDateTime) -> String {
    (utc + BEIJING).format(RUOYI_FMT).to_string()
}

/// For rows that hold the database value directly.
pub fn naive<S: Serializer>(utc: &NaiveDateTime, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&beijing(*utc))
}

pub fn naive_option<S: Serializer>(
    utc: &Option<NaiveDateTime>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match utc {
        Some(value) => naive(value, serializer),
        None => serializer.serialize_none(),
    }
}

pub fn serialize<S>(dt: &DateTime<Utc>, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    naive(&dt.naive_utc(), serializer)
}

pub fn deserialize<'de, D>(deserializer: D) -> Result<DateTime<Utc>, D::Error>
where
    D: Deserializer<'de>,
{
    let raw = String::deserialize(deserializer)?;
    parse_datetime(&raw).map_err(serde::de::Error::custom)
}

pub mod option {
    use super::*;

    pub fn serialize<S>(dt: &Option<DateTime<Utc>>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        naive_option(&dt.map(|value| value.naive_utc()), serializer)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Option<DateTime<Utc>>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let opt = Option::<String>::deserialize(deserializer)?;
        match opt {
            Some(s) if !s.trim().is_empty() => parse_datetime(s.trim())
                .map(Some)
                .map_err(serde::de::Error::custom),
            _ => Ok(None),
        }
    }
}

pub fn parse_datetime(raw: &str) -> Result<DateTime<Utc>, String> {
    if let Ok(dt) = DateTime::parse_from_rfc3339(raw) {
        return Ok(dt.with_timezone(&Utc));
    }
    NaiveDateTime::parse_from_str(raw, "%Y-%m-%d %H:%M:%S%.f")
        .ok()
        .and_then(|time| time.checked_sub_signed(BEIJING))
        .map(|time| time.and_utc())
        .ok_or_else(|| format!("invalid datetime format: {raw}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Serialize;

    #[derive(Serialize, Deserialize)]
    struct Row {
        #[serde(with = "super")]
        at: DateTime<Utc>,
        #[serde(default, with = "super::option")]
        end: Option<DateTime<Utc>>,
    }

    #[test]
    fn shows_and_reads_beijing_time() {
        // 2026-12-31 20:30 UTC is already the next year in Beijing.
        let row: Row =
            serde_json::from_str(r#"{"at":"2027-01-01 04:30:00","end":"2026-12-31T20:30:00Z"}"#)
                .unwrap();
        assert_eq!(row.at.to_rfc3339(), "2026-12-31T20:30:00+00:00");
        assert_eq!(row.end, Some(row.at));
        assert_eq!(
            serde_json::to_string(&row).unwrap(),
            r#"{"at":"2027-01-01 04:30:00","end":"2027-01-01 04:30:00"}"#
        );
    }

    #[test]
    fn accepts_the_known_formats_only() {
        let utc = |raw| parse_datetime(raw).unwrap().to_rfc3339();
        assert_eq!(utc("2027-01-02 08:00:00.250"), "2027-01-02T00:00:00.250+00:00");
        assert_eq!(utc("2027-01-02T08:00:00+08:00"), "2027-01-02T00:00:00+00:00");
        for raw in ["", "2027-01-02", "2027-02-30 00:00:00", "-262143-01-01 00:00:00"] {
            assert!(parse_datetime(raw).is_err(), "{raw}");
        }
        let empty: Row =
            serde_json::from_str(r#"{"at":"2027-01-02 08:00:00","end":" "}"#).unwrap();
        assert!(empty.end.is_none());
    }
}
