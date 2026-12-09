//! Check again (plan 061): a module's insights described anew from what the last walk saw, only when the user presses
//! the card's button. The module may ask its tool again; it never adds a finding or a left-out.

use std::panic::{self, AssertUnwindSafe};

use fresher_core::{
    CancelToken, CommandError, Event, FindingSink, Insight, LeftOutItem, ModuleContext, ModuleError, ModuleId,
    NewFinding, SystemFacts,
};

use crate::Engine;
use crate::error::{lock, lock_anyway};

impl Engine {
    /// Describes the insights of `module` again and publishes them with `InsightsChanged`, in place of the last
    /// scan's. Refused `Busy` while a scan or a cleanup runs, `NoScan` before any scan, `UnknownModule` for a module
    /// not registered or one whose descriptor does not say `with_recheck`. A module that is off or described nothing
    /// in the last scan has nothing to check: nothing runs. A module's failure keeps its insights as they were and is
    /// only logged: a card says its tool's state itself. Insights of a scan begun meanwhile are never replaced.
    pub fn check_insights(&self, module: &str) -> Result<(), CommandError> {
        lock(&self.shared.machine)?.idle()?;
        let unknown = || CommandError::UnknownModule { id: module.into() };
        let id = self.shared.registry.module_id(module).ok_or_else(unknown)?;
        let registered = self.shared.registry.registered().iter().find(|registered| registered.descriptor().id() == id);
        let registered = registered.filter(|registered| registered.descriptor().rechecks()).ok_or_else(unknown)?;
        let (scan, withheld) = {
            let results = lock(&self.shared.results)?;
            let scan = results.last().ok_or(CommandError::NoScan)?.scan;
            if !results.describes(id) {
                return Ok(());
            }
            (scan, results.withheld().clone())
        };
        let settings = {
            let settings = lock(&self.shared.settings)?;
            if !settings.is_enabled(id) {
                return Ok(());
            }
            settings.module(id)
        };

        let ports = &self.shared.ports;
        let system = SystemFacts::new(&ports.system);
        let cancel = CancelToken::new();
        let cx = ModuleContext::new(&*ports.clock, &*ports.commands, &system, &settings, &cancel);
        let mut sink = InsightsOnly { module: id, insights: Vec::new() };
        match panic::catch_unwind(AssertUnwindSafe(|| registered.recheck(&cx, &mut sink))) {
            Ok(Ok(())) => {}
            Ok(Err(ModuleError::Cancelled)) => {
                tracing::warn!(module = module, "a check again was cancelled");
                return Ok(());
            }
            Ok(Err(ModuleError::Failed { reason })) => {
                tracing::warn!(module = module, reason = reason.key().as_str(), "a check again failed");
                return Ok(());
            }
            Err(_) => {
                tracing::error!(module = module, "a module panicked in a check again");
                return Ok(());
            }
        }

        let mut insights = sink.insights;
        for insight in &mut insights {
            insight.retain_parts(|part| !withheld.hides_level(part.danger));
        }
        let kept = {
            let mut results = lock_anyway(&self.shared.results);
            let current = results.last().is_some_and(|last| last.scan == scan) && !results.is_scanning();
            current && results.replace_insights(scan, id, insights.clone())
        };
        if kept {
            self.shared.bus.publish(&Event::InsightsChanged { scan, module: id, insights });
        }
        Ok(())
    }
}

/// The sink of a check again: it keeps the insights, each identity once, and drops any finding or left-out.
struct InsightsOnly {
    module: ModuleId,
    insights: Vec<Insight>,
}

impl FindingSink for InsightsOnly {
    fn push(&mut self, _finding: NewFinding) {
        tracing::warn!(module = self.module.as_str(), "a check again gave a finding; it is dropped");
    }

    fn left_out(&mut self, _left_out: LeftOutItem) {
        tracing::warn!(module = self.module.as_str(), "a check again gave a left-out; it is dropped");
    }

    fn describe(&mut self, insight: Insight) {
        if self.insights.iter().any(|given| given.identity() == insight.identity()) {
            tracing::warn!(
                module = self.module.as_str(),
                identity = insight.identity(),
                "a module described the same identity twice"
            );
            return;
        }
        self.insights.push(insight);
    }
}

#[cfg(test)]
#[path = "recheck_tests.rs"]
mod tests;
