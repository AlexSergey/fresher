//! What a module describes and never offers: figures, parts and the commands the user may run by hand.

use serde::Serialize;
use ts_rs::TS;

use crate::ids::is_kebab_case;
use crate::{ByteSize, DangerLevel, Text, TextKey, ToolCommand, ToolId};

/// The most figures one insight may hold.
pub const MAX_FIGURES: usize = 4;
/// The most parts one insight may hold.
pub const MAX_INSIGHT_PARTS: usize = 8;
/// The most notes one insight may hold.
pub const MAX_NOTES: usize = 4;

/// Space a module describes and never offers (`FindingSink::describe`): never selectable, never counted in a total,
/// never stored or cached. It travels only in the module's `ModuleFinished`; every scan describes again.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Insight {
    identity: String,
    section: InsightSection,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    place: Option<Text>,
    size: ByteSize,
    title: Text,
    summary: Text,
    figures: Vec<Figure>,
    parts: Vec<InsightPart>,
    notes: Vec<Text>,
}

/// Which Suggestions section an insight belongs to: a tool's to look at, or what a holder keeps on the disk.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum InsightSection {
    Tool,
    Holder,
}

/// One number of an insight with its label (the disk file's maximum, the space it takes).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Figure {
    pub label: Text,
    pub size: ByteSize,
}

/// One part of what an insight describes: its size, what it is, what removing it would do, how dangerous that is and
/// the command the user may run by hand.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct InsightPart {
    pub label: Text,
    pub size: ByteSize,
    pub detail: Text,
    pub effect: Text,
    pub danger: DangerLevel,
    pub command: Option<ShownCommand>,
}

/// A command the app shows and the user may copy; the app never runs it. It never forces and never needs quoting, so
/// its `line` pastes into a shell as it is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ShownCommand {
    tool: ToolId,
    args: Vec<String>,
    line: String,
}

/// Why an insight or a shown command was refused.
#[derive(Clone, Debug, thiserror::Error, PartialEq, Eq)]
pub enum InsightError {
    #[error("a shown command has no argument")]
    NoArguments,
    #[error("the argument {arg:?} of a shown command is empty or needs quoting")]
    NeedsQuoting { arg: String },
    #[error("the argument {arg:?} of a shown command forces the tool")]
    Forced { arg: String },
    #[error("the insight identity {identity:?} is not kebab case")]
    Identity { identity: String },
    #[error("an insight holds {count} figures, more than {MAX_FIGURES}")]
    TooManyFigures { count: usize },
    #[error("an insight holds {count} parts, more than {MAX_INSIGHT_PARTS}")]
    TooManyParts { count: usize },
    #[error("an insight holds {count} notes, more than {MAX_NOTES}")]
    TooManyNotes { count: usize },
}

impl ShownCommand {
    /// `tool` with `args`, refused when there is no argument, an argument is empty or holds a character outside ASCII
    /// letters, digits and `. _ / : = @ + -`, or an argument forces the tool (the rule of `ToolCommand::forces`).
    pub fn new(tool: ToolId, args: Vec<String>) -> Result<Self, InsightError> {
        if args.is_empty() {
            return Err(InsightError::NoArguments);
        }
        if let Some(arg) = args.iter().find(|arg| !is_plain_argument(arg)) {
            return Err(InsightError::NeedsQuoting { arg: arg.clone() });
        }
        let forces = |arg: &String| ToolCommand::new(tool, vec![arg.clone()]).is_ok_and(|command| command.forces());
        if let Some(arg) = args.iter().find(|arg| forces(arg)) {
            return Err(InsightError::Forced { arg: arg.clone() });
        }
        let line = std::iter::once(tool.as_str()).chain(args.iter().map(String::as_str)).collect::<Vec<_>>().join(" ");
        Ok(Self { tool, args, line })
    }

    pub const fn tool(&self) -> ToolId {
        self.tool
    }

    pub fn args(&self) -> &[String] {
        &self.args
    }

    /// The tool's id and the arguments joined by single spaces, as the UI shows and copies it.
    pub fn line(&self) -> &str {
        &self.line
    }
}

/// `true` for a non-empty argument a shell takes as it is.
fn is_plain_argument(arg: &str) -> bool {
    !arg.is_empty() && arg.chars().all(|char| char.is_ascii_alphanumeric() || "._/:=@+-".contains(char))
}

impl Insight {
    /// An insight called `identity` (kebab case, unique within its module), refused when the identity is not kebab
    /// case or the figures, parts or notes are more than their maximum.
    pub fn new(
        identity: &str,
        title: Text,
        summary: Text,
        figures: Vec<Figure>,
        parts: Vec<InsightPart>,
        notes: Vec<Text>,
    ) -> Result<Self, InsightError> {
        if !is_kebab_case(identity) {
            return Err(InsightError::Identity { identity: identity.into() });
        }
        if figures.len() > MAX_FIGURES {
            return Err(InsightError::TooManyFigures { count: figures.len() });
        }
        if parts.len() > MAX_INSIGHT_PARTS {
            return Err(InsightError::TooManyParts { count: parts.len() });
        }
        if notes.len() > MAX_NOTES {
            return Err(InsightError::TooManyNotes { count: notes.len() });
        }
        Ok(Self {
            identity: identity.into(),
            section: InsightSection::Tool,
            place: None,
            size: ByteSize::ZERO,
            title,
            summary,
            figures,
            parts,
            notes,
        })
    }

    /// What the insight stands for on the disk (zero when unknown).
    #[must_use]
    pub fn with_size(mut self, size: ByteSize) -> Self {
        self.size = size;
        self
    }

    /// Makes the insight a holder's: `place` says where the user frees what it holds.
    #[must_use]
    pub fn holder(mut self, place: Text) -> Self {
        self.section = InsightSection::Holder;
        self.place = Some(place);
        self
    }

    pub fn identity(&self) -> &str {
        &self.identity
    }

    pub const fn section(&self) -> InsightSection {
        self.section
    }

    /// Where a holder's space is freed; `None` for a tool's insight.
    pub const fn place(&self) -> Option<&Text> {
        self.place.as_ref()
    }

    pub const fn size(&self) -> ByteSize {
        self.size
    }

    pub const fn title(&self) -> &Text {
        &self.title
    }

    pub const fn summary(&self) -> &Text {
        &self.summary
    }

    pub fn figures(&self) -> &[Figure] {
        &self.figures
    }

    pub fn parts(&self) -> &[InsightPart] {
        &self.parts
    }

    pub fn notes(&self) -> &[Text] {
        &self.notes
    }

    /// Keeps only the parts for which `keep` holds, in their order.
    pub fn retain_parts(&mut self, keep: impl FnMut(&InsightPart) -> bool) {
        self.parts.retain(keep);
    }
}

/// One of the system's holders, read by the engine at the end of a scan the user started (plan 061): never a module's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SystemHolder {
    /// The swap in use: memory macOS moved to the disk, given back by a restart.
    Swap,
    /// A macOS update downloaded and kept until it is installed.
    PendingUpdate,
}

impl SystemHolder {
    pub const ALL: [Self; 2] = [Self::Swap, Self::PendingUpdate];

    /// The holder's insight of `size` on the disk: its title, its summary, the size as its one figure and the place
    /// where the user frees it.
    pub fn insight(self, size: ByteSize) -> Insight {
        let (identity, name) = match self {
            Self::Swap => ("swap", "swap"),
            Self::PendingUpdate => ("pending-update", "update"),
        };
        let text = |key: String| Text::new(TextKey::from_valid(key));
        Insight {
            identity: identity.into(),
            section: InsightSection::Holder,
            place: Some(text(format!("core.holder.{name}.place"))),
            size,
            title: text(format!("core.holder.{name}.title")),
            summary: text(format!("core.holder.{name}.summary")),
            figures: vec![Figure { label: text("core.holder.figure.size".into()), size }],
            parts: Vec::new(),
            notes: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{ByteSize, DangerLevel, Figure, InsightPart, ShownCommand, Text, TextKey, ToolId};

    fn docker() -> ToolId {
        ToolId::new("docker").unwrap()
    }

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    fn text(key: &str) -> Text {
        Text::new(TextKey::new(key).unwrap())
    }

    fn figure() -> Figure {
        Figure { label: text("demo.figure"), size: ByteSize::new(4096) }
    }

    fn part(command: Option<ShownCommand>) -> InsightPart {
        InsightPart {
            label: text("demo.part.label"),
            size: ByteSize::new(2048),
            detail: text("demo.part.detail"),
            effect: text("demo.part.effect"),
            danger: DangerLevel::Safe,
            command,
        }
    }

    mod negative {
        use super::{args, docker, figure, part, text};
        use crate::{
            ByteSize, Insight, InsightError, InsightSection, MAX_FIGURES, MAX_INSIGHT_PARTS, MAX_NOTES, ShownCommand,
        };

        #[test]
        fn a_command_without_arguments_is_refused() {
            assert_eq!(ShownCommand::new(docker(), vec![]), Err(InsightError::NoArguments));
        }

        #[test]
        fn an_empty_argument_is_refused() {
            assert_eq!(
                ShownCommand::new(docker(), args(&["image", ""])),
                Err(InsightError::NeedsQuoting { arg: String::new() })
            );
        }

        #[test]
        fn an_argument_that_needs_quoting_is_refused() {
            for arg in ["a b", "a;b", "$HOME", "\"x\""] {
                assert_eq!(
                    ShownCommand::new(docker(), args(&["image", arg])),
                    Err(InsightError::NeedsQuoting { arg: arg.into() }),
                    "{arg}"
                );
            }
        }

        #[test]
        fn every_form_of_force_is_refused() {
            for arg in ["-f", "--force", "--force=true", "-af"] {
                assert_eq!(
                    ShownCommand::new(docker(), args(&["image", "prune", arg])),
                    Err(InsightError::Forced { arg: arg.into() }),
                    "{arg}"
                );
            }
        }

        #[test]
        fn an_identity_not_in_kebab_case_is_refused() {
            for identity in ["", "Docker", "docker_desktop", "docker-", "a b"] {
                assert_eq!(
                    Insight::new(identity, text("demo.title"), text("demo.summary"), vec![], vec![], vec![]),
                    Err(InsightError::Identity { identity: identity.into() }),
                    "{identity}"
                );
            }
        }

        #[test]
        fn an_insight_is_a_tool_with_no_place_by_default() {
            let insight =
                Insight::new("demo", text("demo.title"), text("demo.summary"), vec![], vec![], vec![]).unwrap();

            assert_eq!(insight.section(), InsightSection::Tool);
            assert_eq!(insight.place(), None);
            assert_eq!(insight.size(), ByteSize::ZERO);
        }

        #[test]
        fn too_many_figures_are_refused() {
            let figures = vec![figure(); MAX_FIGURES + 1];

            assert_eq!(
                Insight::new("demo", text("demo.title"), text("demo.summary"), figures, vec![], vec![]),
                Err(InsightError::TooManyFigures { count: MAX_FIGURES + 1 })
            );
        }

        #[test]
        fn too_many_parts_are_refused() {
            let parts = vec![part(None); MAX_INSIGHT_PARTS + 1];

            assert_eq!(
                Insight::new("demo", text("demo.title"), text("demo.summary"), vec![], parts, vec![]),
                Err(InsightError::TooManyParts { count: MAX_INSIGHT_PARTS + 1 })
            );
        }

        #[test]
        fn too_many_notes_are_refused() {
            let notes = vec![text("demo.note"); MAX_NOTES + 1];

            assert_eq!(
                Insight::new("demo", text("demo.title"), text("demo.summary"), vec![], vec![], notes),
                Err(InsightError::TooManyNotes { count: MAX_NOTES + 1 })
            );
        }
    }

    mod positive {
        use serde_json::json;

        use super::{args, docker, figure, part, text};
        use crate::{ByteSize, Insight, InsightSection, MAX_FIGURES, MAX_INSIGHT_PARTS, MAX_NOTES, ShownCommand};

        #[test]
        fn the_line_joins_the_tool_and_its_arguments() {
            let command =
                ShownCommand::new(docker(), args(&["--context", "orbstack", "builder", "prune", "--all"])).unwrap();

            assert_eq!(command.line(), "docker --context orbstack builder prune --all");
            assert_eq!(command.tool(), docker());
            assert_eq!(command.args(), args(&["--context", "orbstack", "builder", "prune", "--all"]));
        }

        #[test]
        fn an_insight_at_every_maximum_is_accepted() {
            let insight = Insight::new(
                "docker-desktop",
                text("demo.title"),
                text("demo.summary"),
                vec![figure(); MAX_FIGURES],
                vec![part(None); MAX_INSIGHT_PARTS],
                vec![text("demo.note"); MAX_NOTES],
            )
            .unwrap();

            assert_eq!(insight.identity(), "docker-desktop");
            assert_eq!(insight.title(), &text("demo.title"));
            assert_eq!(insight.summary(), &text("demo.summary"));
            assert_eq!(insight.figures().len(), MAX_FIGURES);
            assert_eq!(insight.parts().len(), MAX_INSIGHT_PARTS);
            assert_eq!(insight.notes().len(), MAX_NOTES);
        }

        #[test]
        fn a_holder_has_its_place() {
            let insight = Insight::new("mail", text("demo.title"), text("demo.summary"), vec![], vec![], vec![])
                .unwrap()
                .with_size(ByteSize::new(9))
                .holder(text("demo.place"));

            assert_eq!(insight.section(), InsightSection::Holder);
            assert_eq!(insight.place(), Some(&text("demo.place")));
            assert_eq!(insight.size(), ByteSize::new(9));
        }

        #[test]
        fn the_json_shape_holds_the_section_and_the_size() {
            let insight = Insight::new("mail", text("demo.title"), text("demo.summary"), vec![], vec![], vec![])
                .unwrap()
                .with_size(ByteSize::new(9))
                .holder(text("demo.place"));

            let value = serde_json::to_value(insight).unwrap();

            assert_eq!(value["section"], json!("holder"));
            assert_eq!(value["place"], json!({ "key": "demo.place", "args": {} }));
            assert_eq!(value["size"], json!(9));
        }

        #[test]
        fn the_json_shape_is_camel_case_with_the_line() {
            let command = ShownCommand::new(docker(), args(&["volume", "prune"])).unwrap();
            let insight = Insight::new(
                "orbstack",
                text("demo.title"),
                text("demo.summary"),
                vec![figure()],
                vec![part(Some(command))],
                vec![text("demo.note")],
            )
            .unwrap();

            assert_eq!(
                serde_json::to_value(insight).unwrap(),
                json!({
                    "identity": "orbstack",
                    "section": "tool",
                    "size": 0,
                    "title": { "key": "demo.title", "args": {} },
                    "summary": { "key": "demo.summary", "args": {} },
                    "figures": [{ "label": { "key": "demo.figure", "args": {} }, "size": 4096 }],
                    "parts": [{
                        "label": { "key": "demo.part.label", "args": {} },
                        "size": 2048,
                        "detail": { "key": "demo.part.detail", "args": {} },
                        "effect": { "key": "demo.part.effect", "args": {} },
                        "danger": "safe",
                        "command": { "tool": "docker", "args": ["volume", "prune"], "line": "docker volume prune" },
                    }],
                    "notes": [{ "key": "demo.note", "args": {} }],
                })
            );
        }

        #[test]
        fn a_system_holder_is_a_holder_of_its_size_with_its_place() {
            let swap = crate::SystemHolder::Swap.insight(ByteSize::new(4096));

            assert_eq!(
                serde_json::to_value(swap).unwrap(),
                json!({
                    "identity": "swap",
                    "section": "holder",
                    "place": { "key": "core.holder.swap.place", "args": {} },
                    "size": 4096,
                    "title": { "key": "core.holder.swap.title", "args": {} },
                    "summary": { "key": "core.holder.swap.summary", "args": {} },
                    "figures": [{ "label": { "key": "core.holder.figure.size", "args": {} }, "size": 4096 }],
                    "parts": [],
                    "notes": [],
                })
            );
            assert_eq!(crate::SystemHolder::PendingUpdate.insight(ByteSize::ZERO).identity(), "pending-update");
        }
    }
}
