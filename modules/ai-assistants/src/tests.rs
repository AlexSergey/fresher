use fresher_core::{DangerLevel, Module, SettingKind, SettingValue};

use crate::AiAssistantsModule;

mod positive {
    use super::{AiAssistantsModule, DangerLevel, Module, SettingKind, SettingValue};

    #[test]
    fn only_the_categories_filled_by_status_say_so() {
        let module = AiAssistantsModule::new().unwrap();

        let marked: Vec<&str> = module
            .descriptor()
            .categories()
            .iter()
            .filter(|category| category.by_status())
            .map(|category| category.id().as_str())
            .collect();

        assert_eq!(marked, ["ai-assistants.sessions"]);
    }

    #[test]
    fn the_descriptor_holds_the_category_at_high_and_the_setting() {
        let module = AiAssistantsModule::new().unwrap();
        let descriptor = module.descriptor();

        let categories: Vec<_> =
            descriptor.categories().iter().map(|category| (category.id().to_string(), category.danger())).collect();
        assert_eq!(categories, [("ai-assistants.sessions".to_owned(), DangerLevel::High)]);
        assert_eq!(descriptor.settings().len(), 1);
        let setting = &descriptor.settings()[0];
        assert_eq!(setting.key().as_str(), "ai-assistants.older-than-days");
        assert_eq!(setting.default(), &SettingValue::Number(14));
        assert!(matches!(setting.kind(), SettingKind::Number { min: 7, max: 3650, .. }));
        assert_eq!(descriptor.problems().len(), 4);
        assert_eq!(descriptor.kinds().len(), 4);
    }
}
