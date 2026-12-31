//! The module's categories and their danger levels (design, section 3.3): code, since a category id is a
//! `&'static str`.

use fresher_core::DangerLevel;

/// A category of the module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Category {
    Dependencies,
    BuildOutput,
    PythonEnvironments,
    RustBuildCache,
    ToolCaches,
    TerraformCaches,
}

impl Category {
    /// Every category, in the order the module lists them.
    pub(crate) const ALL: [Self; 6] = [
        Self::Dependencies,
        Self::BuildOutput,
        Self::PythonEnvironments,
        Self::RustBuildCache,
        Self::ToolCaches,
        Self::TerraformCaches,
    ];

    /// The category's name: the start of each of its findings' identities (`dependencies/Code/shop/node_modules`).
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Dependencies => "dependencies",
            Self::BuildOutput => "build-output",
            Self::PythonEnvironments => "python-environments",
            Self::RustBuildCache => "rust-build-cache",
            Self::ToolCaches => "tool-caches",
            Self::TerraformCaches => "terraform-caches",
        }
    }

    /// The category's id in the module (`stale-projects.dependencies`).
    pub(crate) const fn id(self) -> &'static str {
        match self {
            Self::Dependencies => "stale-projects.dependencies",
            Self::BuildOutput => "stale-projects.build-output",
            Self::PythonEnvironments => "stale-projects.python-environments",
            Self::RustBuildCache => "stale-projects.rust-build-cache",
            Self::ToolCaches => "stale-projects.tool-caches",
            Self::TerraformCaches => "stale-projects.terraform-caches",
        }
    }

    pub(crate) const fn danger(self) -> DangerLevel {
        match self {
            Self::ToolCaches => DangerLevel::Safe,
            Self::PythonEnvironments | Self::TerraformCaches => DangerLevel::Medium,
            Self::Dependencies | Self::BuildOutput | Self::RustBuildCache => DangerLevel::Low,
        }
    }

    /// Whether an item enters the category with no byte added: the old caches of a `target` do when its project turns
    /// active, since an offered `target` holds them.
    pub(crate) const fn by_status(self) -> bool {
        matches!(self, Self::RustBuildCache)
    }

    /// The category a table row names; `rust-build-cache` is no row's, since a cache is the code's.
    pub(crate) fn of_table(name: &str) -> Option<Self> {
        [Self::Dependencies, Self::BuildOutput, Self::PythonEnvironments, Self::ToolCaches, Self::TerraformCaches]
            .into_iter()
            .find(|c| c.name() == name)
    }
}

#[cfg(test)]
mod tests {
    mod negative {
        use crate::categories::Category;

        #[test]
        fn the_rust_build_cache_is_no_rows_category() {
            assert_eq!(Category::of_table("rust-build-cache"), None);
        }

        #[test]
        fn an_unknown_name_is_no_category() {
            assert_eq!(Category::of_table("dist"), None);
        }
    }

    mod positive {
        use crate::categories::Category;

        #[test]
        fn a_row_names_a_category_by_its_name() {
            assert_eq!(Category::of_table("python-environments"), Some(Category::PythonEnvironments));
        }

        #[test]
        fn a_row_may_name_the_tool_caches() {
            assert_eq!(Category::of_table("tool-caches"), Some(Category::ToolCaches));
        }

        #[test]
        fn a_row_may_name_the_terraform_caches() {
            assert_eq!(Category::of_table("terraform-caches"), Some(Category::TerraformCaches));
        }

        #[test]
        fn tool_caches_are_the_only_safe_category() {
            for category in Category::ALL {
                assert_eq!(category.danger() == fresher_core::DangerLevel::Safe, category == Category::ToolCaches);
            }
        }

        #[test]
        fn an_id_is_the_module_and_the_name() {
            for category in Category::ALL {
                assert_eq!(category.id(), format!("stale-projects.{}", category.name()));
            }
        }
    }
}
