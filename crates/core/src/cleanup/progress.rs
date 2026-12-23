//! What a cleanup tells of the item it has had in hand for long.

use serde::Serialize;
use ts_rs::TS;

/// The item a cleanup has had in hand for long.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, TS)]
pub struct ItemProgress {
    /// Its place in the plan: every item before it has ended.
    pub index: u32,
    /// Whole seconds since the cleanup turned to it.
    pub seconds: u32,
    pub stage: ItemStage,
}

/// What is being done to it. `gone` and `of` always count the same things.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, TS)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum ItemStage {
    /// Its checks run, or its folder is being listed: nothing went yet.
    Checking,
    /// It is deleted permanently: `gone` of `of` files and folders, at any depth.
    Deleting {
        #[ts(type = "number")]
        gone: u64,
        #[ts(type = "number")]
        of: u64,
    },
    /// Its parts go to the Trash one by one: the entries of an emptied folder, or the paths of an item of several.
    MovingParts {
        #[ts(type = "number")]
        gone: u64,
        #[ts(type = "number")]
        of: u64,
    },
    /// One call of macOS moves it whole: nothing to count, and Stop waits for its end.
    Moving,
    /// Its own tool removes it: nothing to count, and Stop waits for its end.
    Tool,
}

#[cfg(test)]
mod tests {
    mod positive {
        use serde_json::json;

        use crate::{CleanupId, Event, ItemProgress, ItemStage};

        fn told(stage: ItemStage) -> serde_json::Value {
            let item = ItemProgress { index: 2, seconds: 125, stage };
            serde_json::to_value(Event::CleanupProgress { cleanup: CleanupId::new(4), item }).unwrap()
        }

        #[test]
        fn the_event_serializes_each_stage() {
            let stages = [
                (ItemStage::Checking, json!({ "kind": "checking" })),
                (
                    ItemStage::Deleting { gone: 12400, of: 50000 },
                    json!({ "kind": "deleting", "gone": 12400, "of": 50000 }),
                ),
                (ItemStage::MovingParts { gone: 3, of: 8 }, json!({ "kind": "moving-parts", "gone": 3, "of": 8 })),
                (ItemStage::Moving, json!({ "kind": "moving" })),
                (ItemStage::Tool, json!({ "kind": "tool" })),
            ];

            for (stage, expected) in stages {
                assert_eq!(
                    told(stage),
                    json!({
                        "type": "cleanup-progress",
                        "cleanup": 4,
                        "item": { "index": 2, "seconds": 125, "stage": expected }
                    })
                );
            }
        }
    }
}
