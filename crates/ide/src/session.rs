use std::path::{Path, PathBuf};

use radrust_core::{
    Action, Bounds, Control, ControlKind, Form, PROPOSAL_VERSION, Project, Proposal, Review, Store,
    revision,
};

pub type Result<T> = std::result::Result<T, String>;

pub struct Session {
    workspace: Option<(Store, Project)>,
    pending: Option<(Proposal, Review)>,
    pub proposed: bool,
    pub selected_form: Option<String>,
    pub selected_control: Option<String>,
    pub tool: Option<ControlKind>,
    pub status: String,
    drag: Option<Drag>,
}

struct Drag {
    id: String,
    original: Bounds,
    start: (f32, f32),
    resize: bool,
}

impl Default for Session {
    fn default() -> Self {
        Self {
            workspace: None,
            pending: None,
            proposed: false,
            selected_form: None,
            selected_control: None,
            tool: None,
            drag: None,
            status: "Open or create a RadRust project.".into(),
        }
    }
}

impl Session {
    pub fn path(&self) -> Option<&Path> {
        self.workspace.as_ref().map(|(store, _)| store.path())
    }

    pub fn project(&self) -> Option<&Project> {
        if self.proposed {
            return self.review().map(|review| &review.after);
        }
        self.workspace.as_ref().map(|(_, project)| project)
    }

    pub fn review(&self) -> Option<&Review> {
        self.pending.as_ref().map(|(_, review)| review)
    }

    pub fn editable(&self) -> bool {
        self.workspace.is_some() && (self.pending.is_none() || self.proposed)
    }

    pub fn form(&self) -> Option<&Form> {
        let project = self.project()?;
        self.selected_form
            .as_deref()
            .and_then(|id| project.form(id).ok())
            .or_else(|| project.forms.first())
    }

    pub fn control(&self) -> Option<&Control> {
        let id = self.selected_control.as_deref()?;
        self.form()?
            .controls
            .iter()
            .find(|control| control.id == id)
    }

    pub fn open(&mut self, path: PathBuf) -> Result<()> {
        let store = Store::new(path);
        let project = store.read().map_err(display)?;
        self.clear_review();
        self.selected_control = None;
        self.selected_form = project.forms.first().map(|form| form.id.clone());
        self.status = format!("Opened {}.", project.name);
        self.workspace = Some((store, project));
        Ok(())
    }

    pub fn create(&mut self, mut path: PathBuf) -> Result<()> {
        if path.extension().is_none() {
            path.set_extension("radform.json");
        }
        let file_name = path.file_name().unwrap_or_default().to_string_lossy();
        let name = file_name
            .strip_suffix(".radform.json")
            .unwrap_or(&file_name)
            .to_owned();
        Store::new(&path)
            .initialize(&Project::new(name))
            .map_err(display)?;
        self.open(path)?;
        self.status = "Project created. Choose a control from the palette to place it.".into();
        Ok(())
    }

    pub fn reload(&mut self) -> Result<()> {
        let (store, project) = self
            .workspace
            .as_mut()
            .ok_or("Open a project to reload it.")?;
        *project = store.read().map_err(display)?;
        self.clear_review();
        self.status = "Project reloaded.".into();
        Ok(())
    }

    pub fn open_proposal(&mut self, path: &Path) -> Result<()> {
        let proposal = Proposal::load(path).map_err(display)?;
        let (store, project) = self
            .workspace
            .as_mut()
            .ok_or("Open a project before reviewing a proposal.")?;
        let reviewed = store.review(&proposal).map_err(display)?;
        *project = reviewed.before.clone();
        self.pending = Some((proposal, reviewed));
        self.compare(true);
        self.status = "Compare both versions or edit the proposal before accepting it.".into();
        Ok(())
    }

    pub fn compare(&mut self, proposed: bool) {
        self.proposed = proposed && self.pending.is_some();
        self.cancel_gesture();
    }

    pub fn accept(&mut self) -> Result<()> {
        let (proposal, _) = self
            .pending
            .as_ref()
            .ok_or("Open a proposal to accept it.")?;
        let (store, project) = self
            .workspace
            .as_mut()
            .ok_or("Open the proposal’s project.")?;
        *project = store.apply(proposal).map_err(display)?.after;
        self.clear_review();
        self.status = "Proposal accepted and saved.".into();
        Ok(())
    }

    pub fn reject(&mut self) {
        self.clear_review();
        self.status = "Proposal rejected.".into();
    }

    fn clear_review(&mut self) {
        self.pending = None;
        self.compare(false);
    }

    pub fn edit(&mut self, action: Action, description: &str) -> Result<()> {
        if !self.editable() {
            return Err("Open a project or switch to Proposed to edit the form.".into());
        }
        let (store, project) = self
            .workspace
            .as_mut()
            .ok_or("Open a project to edit it.")?;
        if let Some((proposal, review)) = &mut self.pending {
            let mut next = proposal.clone();
            next.actions.push(action);
            *review = store.review(&next).map_err(display)?;
            *proposal = next;
            self.status =
                "Proposal revised. Accept to save or reject to discard the changes.".into();
        } else {
            let proposal = Proposal {
                version: PROPOSAL_VERSION,
                base_revision: revision(project),
                description: description.into(),
                actions: vec![action],
            };
            *project = store.apply(&proposal).map_err(display)?.after;
            self.status = format!("{description}. Project saved.");
        }
        Ok(())
    }

    pub fn new_form(&mut self) -> Result<()> {
        let project = self.project().ok_or("Open a project to add a form.")?;
        let (number, id) = (1..=project.forms.len() + 1)
            .map(|number| (number, format!("form_{number}")))
            .find(|(_, id)| project.forms.iter().all(|form| form.id != *id))
            .ok_or("Could not assign a form ID.")?;
        self.edit(
            Action::AddForm {
                form: Form {
                    id: id.clone(),
                    title: format!("Form {number}"),
                    width: 250,
                    height: 150,
                    controls: vec![],
                },
            },
            "Form added",
        )?;
        self.select_form(id);
        Ok(())
    }

    pub fn remove(&mut self) -> Result<()> {
        let form_id = self.form().ok_or("Select a form.")?.id.clone();
        if let Some(control) = self.control() {
            self.edit(
                Action::RemoveControl {
                    form_id,
                    control_id: control.id.clone(),
                },
                "Control removed",
            )?;
        } else {
            self.edit(Action::RemoveForm { form_id }, "Form removed")?;
        }
        self.selected_control = None;
        Ok(())
    }

    pub fn select_form(&mut self, id: String) {
        self.cancel_gesture();
        self.selected_form = Some(id);
        self.selected_control = None;
    }

    pub fn select_control(&mut self, id: String) {
        self.cancel_gesture();
        self.selected_control = Some(id);
    }

    pub fn arm_tool(&mut self, kind: ControlKind) {
        if !self.editable() {
            return;
        }
        let previous = self.tool;
        self.cancel_gesture();
        if previous != Some(kind) {
            self.tool = Some(kind);
            self.status = format!(
                "Click the form to place a {}. Esc cancels.",
                kind.label().to_lowercase()
            );
        } else {
            self.status = "Placement cancelled.".into();
        }
    }

    pub fn cancel_gesture(&mut self) {
        self.drag = None;
        self.tool = None;
    }

    fn place(&mut self, kind: ControlKind, x: f32, y: f32) -> Result<()> {
        let form = self.form().ok_or("Select a form.")?;
        let id = (1..=form.controls.len() + 1)
            .map(|number| format!("control_{number}"))
            .find(|id| form.controls.iter().all(|control| control.id != *id))
            .ok_or("Could not assign a control ID.")?;
        let (width, height) = match kind {
            ControlKind::Label => (75, 12),
            ControlKind::TextInput => (100, 15),
            ControlKind::Button => (66, 17),
            ControlKind::Checkbox => (94, 14),
        };
        let width = width.min(form.width);
        let control = Control {
            id: id.clone(),
            kind,
            handler: None,
            text: if kind == ControlKind::TextInput {
                String::new()
            } else {
                kind.label().into()
            },
            bounds: Bounds {
                x: (x.round() as i32).clamp(0, i32::from(form.width - width)) as u16,
                y: (y.round() as i32).clamp(0, i32::from(form.height - height)) as u16,
                width,
                height,
            },
        };
        self.edit(
            Action::AddControl {
                form_id: form.id.clone(),
                control,
            },
            "Control placed",
        )?;
        self.select_control(id);
        Ok(())
    }

    pub fn pointer_start(&mut self, x: f32, y: f32, grip: f32) -> Result<()> {
        if let Some(kind) = self.tool.take() {
            return self.place(kind, x, y);
        }
        let hit = self.form().and_then(|form| {
            form.controls.iter().rev().find(|control| {
                let bounds = control.bounds;
                (f32::from(bounds.x)..f32::from(bounds.x + bounds.width)).contains(&x)
                    && (f32::from(bounds.y)..f32::from(bounds.y + bounds.height)).contains(&y)
            })
        });
        if let Some(control) = hit {
            let bounds = control.bounds;
            let resize = self.selected_control.as_ref() == Some(&control.id)
                && x >= f32::from(bounds.x + bounds.width) - grip
                && y >= f32::from(bounds.y + bounds.height) - grip;
            let id = control.id.clone();
            self.drag = self.editable().then(|| Drag {
                id: id.clone(),
                original: bounds,
                start: (x, y),
                resize,
            });
            self.selected_control = Some(id);
        } else {
            self.selected_control = None;
            self.drag = None;
        }
        Ok(())
    }

    pub fn pointer_bounds(&self, x: f32, y: f32) -> Option<(&str, Bounds)> {
        let drag = self.drag.as_ref()?;
        let form = self.form()?;
        let dx = (x - drag.start.0).round() as i32;
        let dy = (y - drag.start.1).round() as i32;
        Some((&drag.id, adjust(form, drag.original, dx, dy, drag.resize)))
    }

    pub fn pointer_end(&mut self, x: f32, y: f32) -> Result<()> {
        let bounds = self.pointer_bounds(x, y).map(|(_, bounds)| bounds);
        self.drag = None;
        if let Some(bounds) = bounds {
            self.set_bounds(bounds)?;
        }
        Ok(())
    }

    pub fn nudge(&mut self, x: i32, y: i32) -> Result<()> {
        if let Some((form, control)) = self.form().zip(self.control()) {
            self.set_bounds(adjust(form, control.bounds, x, y, false))?;
        }
        Ok(())
    }

    fn set_bounds(&mut self, bounds: Bounds) -> Result<()> {
        let Some(mut control) = self.control().cloned() else {
            return Ok(());
        };
        if control.bounds != bounds {
            control.bounds = bounds;
            let form_id = self.form().ok_or("Select a form.")?.id.clone();
            self.edit(
                Action::SetControl { form_id, control },
                "Control bounds updated",
            )?;
        }
        Ok(())
    }
}

fn adjust(form: &Form, mut bounds: Bounds, dx: i32, dy: i32, resize: bool) -> Bounds {
    let update = |value: u16, delta, min, max: u16| {
        i32::from(value)
            .saturating_add(delta)
            .clamp(min, i32::from(max)) as u16
    };
    if resize {
        bounds.width = update(bounds.width, dx, 1, form.width - bounds.x);
        bounds.height = update(bounds.height, dy, 1, form.height - bounds.y);
    } else {
        bounds.x = update(bounds.x, dx, 0, form.width - bounds.width);
        bounds.y = update(bounds.y, dy, 0, form.height - bounds.height);
    }
    bounds
}

fn display(error: radrust_core::Error) -> String {
    error.to_string()
}
