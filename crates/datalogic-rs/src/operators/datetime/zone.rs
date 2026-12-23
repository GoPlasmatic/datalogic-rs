//! IANA time zones, for the optional zone argument of `format_date` and
//! `parse_date`. The only module that knows which crate has the table.

use jiff::Timestamp;
use jiff::tz::{AmbiguousOffset, Offset, TimeZone};

/// A zone from the IANA table compiled into the crate. Never the system's
/// tzdata files: a rule gives the same result on every host.
pub(crate) struct Zone(TimeZone);

impl Zone {
    /// Looks up an IANA name, letter case included (`"UTC"`, not `"utc"`).
    pub(crate) fn get(name: &str) -> Option<Zone> {
        let zone = TimeZone::get(name).ok()?;
        // The lookup itself ignores case.
        (zone.iana_name() == Some(name)).then_some(Zone(zone))
    }

    /// Runs `f` with the UTC offset in seconds and the abbreviation (`"EST"`)
    /// in force at a Unix time.
    pub(super) fn at<R>(&self, unix: i64, f: impl FnOnce(i32, &str) -> R) -> R {
        let info = self.0.to_offset_info(timestamp(unix));
        f(info.offset().seconds(), info.abbreviation())
    }

    /// The UTC offset in seconds when the zone's clocks show `wall` (the
    /// wall-clock reading as if it were UTC, in Unix seconds). The earlier
    /// instant's when they show it twice, `None` when they skip it.
    pub(super) fn offset_of_wall(&self, wall: i64) -> Option<i32> {
        let wall = Offset::UTC.to_datetime(timestamp(wall));
        match self.0.to_ambiguous_timestamp(wall).offset() {
            AmbiguousOffset::Unambiguous { offset } => Some(offset.seconds()),
            AmbiguousOffset::Fold { before, .. } => Some(before.seconds()),
            AmbiguousOffset::Gap { .. } => None,
        }
    }
}

/// jiff's range ends inside the years -9999 and 9999, short of
/// `DataDateTime`'s. Beyond it, the offset at the nearest end stands in.
fn timestamp(unix: i64) -> Timestamp {
    let unix = unix.clamp(Timestamp::MIN.as_second(), Timestamp::MAX.as_second());
    Timestamp::from_second(unix).expect("clamped to the valid range")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offset_at(zone: &str, unix: i64) -> (i32, String) {
        Zone::get(zone)
            .unwrap()
            .at(unix, |offset, name| (offset, name.to_string()))
    }

    #[test]
    fn names_are_exact() {
        for name in ["UTC", "Etc/UTC", "Asia/Kolkata", "Asia/Calcutta", "EST5EDT"] {
            assert!(Zone::get(name).is_some(), "{name}");
        }
        for name in [
            "",
            "utc",
            "asia/kolkata",
            "Etc/Unknown",
            "Mars/Base",
            "../UTC",
        ] {
            assert!(Zone::get(name).is_none(), "{name}");
        }
    }

    #[test]
    fn offsets_follow_dst() {
        assert_eq!(
            offset_at("America/New_York", 1_705_320_000),
            (-18_000, "EST".into())
        );
        assert_eq!(
            offset_at("America/New_York", 1_721_044_800),
            (-14_400, "EDT".into())
        );
        // 2150-07-15: the rule goes on past the end of the table.
        assert_eq!(
            offset_at("America/New_York", 5_697_172_800),
            (-14_400, "EDT".into())
        );
        // Far outside jiff's range on both sides.
        assert_eq!(offset_at("Asia/Kolkata", i64::MAX).0, 19_800);
        offset_at("Asia/Kolkata", i64::MIN);
    }

    #[test]
    fn wall_clock_folds_and_gaps() {
        let zone = Zone::get("America/New_York").unwrap();
        // 2024-11-03 01:30 happens twice; 2024-03-10 02:30 never.
        assert_eq!(zone.offset_of_wall(1_730_597_400), Some(-14_400));
        assert_eq!(zone.offset_of_wall(1_710_037_800), None);
        assert_eq!(zone.offset_of_wall(1_705_320_000), Some(-18_000));
    }
}
