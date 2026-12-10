//! The description from the values of `Info.plist`.

use std::collections::BTreeMap;

use fresher_core::Timestamp;
use fresher_core::plist::PlistValue;

use super::{Description, INFO_KEYS};

const MADE: u64 = 1_700_000_000;

fn text(value: &str) -> PlistValue {
    PlistValue::Text(value.into())
}

fn values(pairs: &[(&str, PlistValue)]) -> BTreeMap<String, PlistValue> {
    pairs.iter().map(|(key, value)| ((*key).to_owned(), value.clone())).collect()
}

fn date() -> PlistValue {
    PlistValue::Date(Timestamp::from_secs(MADE))
}

mod negative {
    use super::*;

    #[test]
    fn a_description_without_a_name_is_none() {
        let values = values(&[("Product Name", text("iPhone")), ("Last Backup Date", date())]);

        assert_eq!(Description::from_values(&values), None);
    }

    #[test]
    fn a_whitespace_name_counts_as_missing() {
        let values =
            values(&[("Display Name", text(" \t ")), ("Product Name", text("iPhone")), ("Last Backup Date", date())]);

        assert_eq!(Description::from_values(&values), None);
    }

    #[test]
    fn a_description_without_a_model_is_none() {
        let values = values(&[("Display Name", text("Anna's phone")), ("Last Backup Date", date())]);

        assert_eq!(Description::from_values(&values), None);
    }

    #[test]
    fn a_description_without_a_date_is_none() {
        let values = values(&[("Display Name", text("Anna's phone")), ("Product Name", text("iPhone"))]);

        assert_eq!(Description::from_values(&values), None);
    }

    #[test]
    fn a_date_given_as_text_is_none() {
        let values = values(&[
            ("Display Name", text("Anna's phone")),
            ("Product Name", text("iPhone")),
            ("Last Backup Date", text("2023-11-14")),
        ]);

        assert_eq!(Description::from_values(&values), None);
    }

    #[test]
    fn a_name_given_as_a_date_is_none() {
        let values =
            values(&[("Display Name", date()), ("Product Name", text("iPhone")), ("Last Backup Date", date())]);

        assert_eq!(Description::from_values(&values), None);
    }
}

mod positive {
    use super::*;

    #[test]
    fn the_display_name_wins_over_the_device_name() {
        let values = values(&[
            ("Display Name", text("Anna's phone")),
            ("Device Name", text("iPhone")),
            ("Product Name", text("iPhone 13")),
            ("Last Backup Date", date()),
        ]);

        let description = Description::from_values(&values).expect("described");

        assert_eq!(description.device, "Anna's phone");
    }

    #[test]
    fn the_product_name_wins_over_the_product_type() {
        let values = values(&[
            ("Device Name", text("Anna's phone")),
            ("Product Name", text("iPhone 13")),
            ("Product Type", text("iPhone14,5")),
            ("Last Backup Date", date()),
        ]);

        let description = Description::from_values(&values).expect("described");

        assert_eq!(description.model, "iPhone 13");
    }

    #[test]
    fn the_device_name_and_the_product_type_still_describe_it() {
        let values = values(&[
            ("Display Name", text("")),
            ("Device Name", text("Anna's phone")),
            ("Product Type", text("iPhone14,5")),
            ("Last Backup Date", date()),
        ]);

        let description = Description::from_values(&values).expect("described");

        assert_eq!(
            description,
            Description { device: "Anna's phone".into(), model: "iPhone14,5".into(), made: Timestamp::from_secs(MADE) }
        );
    }

    #[test]
    fn the_module_asks_for_exactly_the_keys_it_reads() {
        assert_eq!(INFO_KEYS, ["Display Name", "Device Name", "Product Name", "Product Type", "Last Backup Date"]);
    }
}
