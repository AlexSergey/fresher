mod negative {
    use fresher_core::Timestamp;

    use crate::time::utc;

    #[test]
    fn the_largest_timestamp_is_written_without_a_panic() {
        assert!(utc(Timestamp::from_secs(u64::MAX)).ends_with('Z'));
    }
}

mod positive {
    use fresher_core::Timestamp;

    use crate::time::utc;

    #[test]
    fn writes_the_epoch() {
        assert_eq!(utc(Timestamp::from_secs(0)), "1970-01-01T00:00:00Z");
    }

    #[test]
    fn writes_a_time_of_this_year() {
        assert_eq!(utc(Timestamp::from_secs(super::super::NOW)), "2026-12-11T14:03:05Z");
    }

    #[test]
    fn writes_leap_days_and_a_century_that_is_not_a_leap_year() {
        assert_eq!(utc(Timestamp::from_secs(1_709_251_199)), "2024-02-29T23:59:59Z");
        assert_eq!(utc(Timestamp::from_secs(4_107_542_400)), "2100-03-01T00:00:00Z");
    }
}
