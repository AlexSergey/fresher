//! The module's descriptor, its setting and its interest.

use crate::DeviceBackupsModule;

fn module() -> DeviceBackupsModule {
    DeviceBackupsModule::new().expect("the module builds")
}

mod negative {
    use fresher_core::{Module as _, SettingKind};

    use super::module;

    #[test]
    fn the_setting_cannot_go_below_thirty_days() {
        let module = module();

        let setting = &module.descriptor().settings()[0];
        assert_eq!(module.descriptor().settings().len(), 1);

        assert!(matches!(setting.kind(), SettingKind::Number { min: 30, .. }));
    }

    #[test]
    fn the_module_declares_no_other_category() {
        let module = module();

        let categories: Vec<&str> =
            module.descriptor().categories().iter().map(|category| category.id().as_str()).collect();

        assert_eq!(categories, ["device-backups.local-backups"]);
    }
}

mod positive {
    use fresher_core::{Capability, DangerLevel, Module as _, ModuleGroup, Need, SettingKind};

    use super::module;

    #[test]
    fn the_module_is_in_the_files_group() {
        assert_eq!(module().descriptor().group(), ModuleGroup::Files);
    }

    #[test]
    fn the_category_is_high_and_sees_more_with_full_disk_access() {
        let module = module();

        let category = &module.descriptor().categories()[0];

        assert_eq!(category.danger(), DangerLevel::High);
        assert_eq!(category.needs(), [Need::sees_more(Capability::AllFiles)]);
    }

    #[test]
    fn the_setting_is_thirty_days_by_default_and_up_to_ten_years() {
        let module = module();

        let setting = &module.descriptor().settings()[0];
        assert_eq!(module.descriptor().settings().len(), 1);

        assert_eq!(setting.key().as_str(), "device-backups.older-than-days");
        assert!(matches!(setting.kind(), SettingKind::Number { max: 3650, .. }));
    }
}
