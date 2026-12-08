use std::collections::BTreeSet;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;

pub const PROJECT_VERSION: u32 = 1;
pub const PROPOSAL_VERSION: u32 = 1;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Error)]
pub enum Error {
    #[error("{0}")]
    Invalid(String),
    #[error("project revision changed (expected {expected}, found {actual})")]
    Conflict { expected: String, actual: String },
    #[error("{path}: {source}")]
    Io {
        path: std::path::PathBuf,
        source: std::io::Error,
    },
    #[error("invalid JSON: {0}")]
    Json(#[from] serde_json::Error),
}

impl Error {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Invalid(_) => "invalid_project_or_proposal",
            Self::Conflict { .. } => "revision_conflict",
            Self::Io { .. } => "io_error",
            Self::Json(_) => "invalid_json",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub version: u32,
    pub name: String,
    pub forms: Vec<Form>,
}

impl Project {
    pub fn new(name: String) -> Self {
        Self {
            version: PROJECT_VERSION,
            forms: vec![Form {
                id: "main".into(),
                title: name.clone(),
                width: 250,
                height: 150,
                controls: Vec::new(),
            }],
            name,
        }
    }

    pub fn validate(&self) -> Result<()> {
        require(self.version == PROJECT_VERSION, || {
            format!("unsupported project version {}", self.version)
        })?;
        validate_line(&self.name, "project name", 100, false)?;
        require((1..=64).contains(&self.forms.len()), || {
            "a project must contain between 1 and 64 forms".into()
        })?;
        let mut ids = BTreeSet::new();
        for form in &self.forms {
            require(ids.insert(&form.id), || {
                format!("duplicate form ID {}", form.id)
            })?;
            form.validate()?;
        }
        Ok(())
    }

    pub fn form(&self, id: &str) -> Result<&Form> {
        self.forms
            .iter()
            .find(|form| form.id == id)
            .ok_or_else(|| Error::Invalid(format!("unknown form {id}")))
    }

    fn form_mut(&mut self, id: &str) -> Result<&mut Form> {
        self.forms
            .iter_mut()
            .find(|form| form.id == id)
            .ok_or_else(|| Error::Invalid(format!("unknown form {id}")))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Form {
    pub id: String,
    pub title: String,
    /// Dimensions in dialog units, measured using the form's font.
    pub width: u16,
    pub height: u16,
    pub controls: Vec<Control>,
}

impl Form {
    pub fn validate(&self) -> Result<()> {
        validate_id(&self.id, "form ID")?;
        validate_line(&self.title, "form title", 100, false)?;
        require(
            (30..=1600).contains(&self.width) && (20..=1200).contains(&self.height),
            || {
                format!(
                    "form {} must be between 30×20 and 1600×1200 dialog units",
                    self.id
                )
            },
        )?;
        require(self.controls.len() <= 256, || {
            format!("form {} exceeds 256 controls", self.id)
        })?;
        let mut ids = BTreeSet::new();
        for control in &self.controls {
            validate_id(&control.id, "control ID")?;
            require(ids.insert(&control.id), || {
                format!("duplicate control {} in {}", control.id, self.id)
            })?;
            validate_line(&control.text, "control text", 500, true)?;
            let bounds = control.bounds;
            require(
                bounds.width > 0
                    && bounds.height > 0
                    && u32::from(bounds.x) + u32::from(bounds.width) <= u32::from(self.width)
                    && u32::from(bounds.y) + u32::from(bounds.height) <= u32::from(self.height),
                || format!("control {} extends beyond form {}", control.id, self.id),
            )?;
            if let Some(handler) = &control.handler {
                require(control.kind.event().is_some(), || {
                    format!("control {} does not expose an event", control.id)
                })?;
                validate_handler(handler)?;
            }
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Control {
    pub id: String,
    pub kind: ControlKind,
    pub text: String,
    pub bounds: Bounds,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handler: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Bounds {
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ControlKind {
    Label,
    TextInput,
    Button,
    Checkbox,
}

impl ControlKind {
    pub const ALL: [Self; 4] = [Self::Label, Self::TextInput, Self::Button, Self::Checkbox];

    pub fn label(self) -> &'static str {
        match self {
            Self::Label => "Label",
            Self::TextInput => "Text input",
            Self::Button => "Button",
            Self::Checkbox => "Checkbox",
        }
    }

    pub fn event(self) -> Option<&'static str> {
        match self {
            Self::Label => None,
            Self::TextInput => Some("changed"),
            Self::Button => Some("clicked"),
            Self::Checkbox => Some("toggled"),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Proposal {
    pub version: u32,
    pub base_revision: String,
    pub description: String,
    pub actions: Vec<Action>,
}

#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    AddForm {
        form: Form,
    },
    RemoveForm {
        form_id: String,
    },
    SetForm {
        form_id: String,
        title: String,
        width: u16,
        height: u16,
    },
    AddControl {
        form_id: String,
        control: Control,
    },
    SetControl {
        form_id: String,
        control: Control,
    },
    RemoveControl {
        form_id: String,
        control_id: String,
    },
    MoveControl {
        form_id: String,
        control_id: String,
        index: usize,
    },
}

impl Action {
    fn apply(&self, project: &mut Project) -> Result<()> {
        match self {
            Self::AddForm { form } => project.forms.push(form.clone()),
            Self::RemoveForm { form_id } => {
                let index = project
                    .forms
                    .iter()
                    .position(|form| form.id == *form_id)
                    .ok_or_else(|| Error::Invalid(format!("unknown form {form_id}")))?;
                project.forms.remove(index);
            }
            Self::SetForm {
                form_id,
                title,
                width,
                height,
            } => {
                let form = project.form_mut(form_id)?;
                form.title.clone_from(title);
                form.width = *width;
                form.height = *height;
            }
            Self::AddControl { form_id, control } => {
                project.form_mut(form_id)?.controls.push(control.clone());
            }
            Self::SetControl { form_id, control } => {
                let form = project.form_mut(form_id)?;
                let index = control_index(form, &control.id)?;
                form.controls[index] = control.clone();
            }
            Self::RemoveControl {
                form_id,
                control_id,
            } => {
                let form = project.form_mut(form_id)?;
                let index = control_index(form, control_id)?;
                form.controls.remove(index);
            }
            Self::MoveControl {
                form_id,
                control_id,
                index,
            } => {
                let form = project.form_mut(form_id)?;
                require(*index < form.controls.len(), || {
                    format!("control index {index} is out of range in {form_id}")
                })?;
                let previous = control_index(form, control_id)?;
                let control = form.controls.remove(previous);
                form.controls.insert(*index, control);
            }
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Review {
    pub base_revision: String,
    pub revision: String,
    pub description: String,
    pub before: Project,
    pub after: Project,
}

pub fn revision(project: &Project) -> String {
    // The form model contains only strings, integers, enums, and ordered collections.
    let bytes = serde_json::to_vec(project).expect("project values are JSON serializable");
    format!("{:x}", Sha256::digest(bytes))
}

pub fn review(project: &Project, proposal: &Proposal) -> Result<Review> {
    require(proposal.version == PROPOSAL_VERSION, || {
        format!("unsupported proposal version {}", proposal.version)
    })?;
    require((1..=1024).contains(&proposal.actions.len()), || {
        "a proposal must contain between 1 and 1024 actions".into()
    })?;
    require(
        !proposal.description.trim().is_empty()
            && proposal.description.len() <= 4000
            && !proposal.description.contains('\0'),
        || "a proposal requires a description of at most 4000 bytes".into(),
    )?;
    let base_revision = revision(project);
    if proposal.base_revision != base_revision {
        return Err(Error::Conflict {
            expected: proposal.base_revision.clone(),
            actual: base_revision,
        });
    }
    let mut after = project.clone();
    for (index, action) in proposal.actions.iter().enumerate() {
        action
            .apply(&mut after)
            .map_err(|error| Error::Invalid(format!("action {}: {error}", index + 1)))?;
    }
    after.validate()?;
    Ok(Review {
        base_revision,
        revision: revision(&after),
        description: proposal.description.clone(),
        before: project.clone(),
        after,
    })
}

fn control_index(form: &Form, id: &str) -> Result<usize> {
    form.controls
        .iter()
        .position(|control| control.id == id)
        .ok_or_else(|| Error::Invalid(format!("unknown control {id} in {}", form.id)))
}

fn require(valid: bool, message: impl FnOnce() -> String) -> Result<()> {
    if valid {
        Ok(())
    } else {
        Err(Error::Invalid(message()))
    }
}

fn validate_line(text: &str, field: &str, maximum: usize, allow_empty: bool) -> Result<()> {
    require(
        (allow_empty || !text.trim().is_empty())
            && text.chars().count() <= maximum
            && !text.chars().any(char::is_control),
        || format!("invalid {field}; expected one line of at most {maximum} characters"),
    )
}

fn validate_id(id: &str, field: &str) -> Result<()> {
    require(
        !id.is_empty()
            && id.len() <= 64
            && id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-')),
        || {
            format!(
                "invalid {field} {id:?}; use 1–64 ASCII letters, numbers, underscores, or hyphens"
            )
        },
    )
}

fn validate_handler(handler: &str) -> Result<()> {
    require(
        handler.len() <= 128
            && handler.split("::").all(|part| {
                let mut bytes = part.bytes();
                bytes
                    .next()
                    .is_some_and(|byte| byte.is_ascii_alphabetic() || byte == b'_')
                    && bytes.all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
            }),
        || format!("invalid handler name {handler:?}; use a Rust-style path"),
    )
}
