//! The module under test, built once for every integration test file.

use fresher_module_device_backups::DeviceBackupsModule;

pub(crate) fn device_backups() -> DeviceBackupsModule {
    DeviceBackupsModule::new().unwrap()
}
