use std::cell::RefCell;
use std::io;
use std::path::PathBuf;
use std::ptr::{null, null_mut};

use radrust_core::{
    Action, Bounds, Control, ControlKind, Form, PROPOSAL_VERSION, Project, Proposal, Review, Store,
    revision,
};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Controls::{
    BST_CHECKED, BST_UNCHECKED, CheckDlgButton, CheckRadioButton, EM_SETLIMITTEXT,
    IsDlgButtonChecked,
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::canvas::{self, Canvas};
use crate::form_dialog::edit_form;
use crate::ids::*;
use crate::native::{
    self, FileChoice, enable, item, message, number, push_string, set_text, show, text,
};

pub fn run(path: Option<PathBuf>) {
    let mut designer = Designer::default();
    if let Some(path) = path
        && let Err(error) = designer.open(path)
    {
        designer.status = error;
    }
    let state = RefCell::new(designer);
    if let Err(error) = run_window(&state) {
        unsafe {
            MessageBoxW(
                null_mut(),
                native::wide(&error.to_string()).as_ptr(),
                native::wide("RadRust Designer").as_ptr(),
                MB_ICONERROR,
            );
        }
    }
}

fn run_window(state: &RefCell<Designer>) -> io::Result<()> {
    let dialog = create_window(state)?;
    unsafe {
        ShowWindow(dialog, SW_SHOW);
        let mut message = MSG::default();
        loop {
            let result = GetMessageW(&mut message, null_mut(), 0, 0);
            if result < 0 {
                let error = io::Error::last_os_error();
                DestroyWindow(dialog);
                return Err(error);
            }
            if result == 0 {
                return Ok(());
            }
            if IsDialogMessageW(dialog, &message) == 0 {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
    }
}

fn create_window(state: &RefCell<Designer>) -> io::Result<HWND> {
    let dialog = unsafe {
        CreateDialogParamW(
            GetModuleHandleW(null()),
            IDD_DESIGNER as usize as *const u16,
            null_mut(),
            Some(dialog_proc),
            std::ptr::from_ref(state) as isize,
        )
    };
    if dialog.is_null() {
        Err(io::Error::last_os_error())
    } else {
        Ok(dialog)
    }
}

unsafe extern "system" fn dialog_proc(
    dialog: HWND,
    msg: u32,
    wparam: usize,
    lparam: isize,
) -> isize {
    if msg == WM_CLOSE {
        unsafe { DestroyWindow(dialog) };
        return 1;
    }
    if msg == WM_DESTROY {
        unsafe { PostQuitMessage(0) };
        return 1;
    }
    if msg == WM_INITDIALOG {
        unsafe { SetWindowLongPtrW(dialog, GWLP_USERDATA, lparam) };
    }
    if !matches!(
        msg,
        WM_INITDIALOG | WM_COMMAND | canvas::SELECT | canvas::COMMIT
    ) {
        return 0;
    }

    // The creator keeps this state alive for the lifetime of the dialog.
    // Updating native controls can send synchronous notifications back to this procedure.
    let pointer = unsafe { GetWindowLongPtrW(dialog, GWLP_USERDATA) } as *const RefCell<Designer>;
    let Some(state) = (unsafe { pointer.as_ref() }) else {
        return 0;
    };
    let Ok(mut state) = state.try_borrow_mut() else {
        return 0;
    };
    if msg == WM_INITDIALOG {
        for kind in ControlKind::ALL {
            push_string(dialog, IDC_PALETTE, CB_ADDSTRING, kind.label());
        }
        message(dialog, IDC_PALETTE, CB_SETCURSEL, 0, 0);
        for (id, limit) in [
            (IDC_TEXT, 1000),
            (IDC_HANDLER, 128),
            (IDC_X, 4),
            (IDC_Y, 4),
            (IDC_WIDTH, 4),
            (IDC_HEIGHT, 4),
        ] {
            message(dialog, id, EM_SETLIMITTEXT, limit, 0);
        }
        state.render(dialog);
        return 1;
    }
    if msg == canvas::SELECT {
        if state
            .preview
            .as_ref()
            .is_some_and(|preview| preview.handle() == lparam as HWND)
        {
            message(dialog, IDC_CONTROLS, LB_SETCURSEL, wparam, 0);
            state.select_control(dialog, wparam);
        }
        return 1;
    }
    if msg == canvas::COMMIT {
        if let Some(edit) = state
            .preview
            .as_ref()
            .filter(|preview| preview.handle() == lparam as HWND)
            .and_then(Canvas::take_edit)
        {
            if let Err(error) = state.edit_canvas(dialog, edit) {
                state.status = error;
            }
            state.render(dialog);
        }
        return 1;
    }

    let id = wparam as u16 as i32;
    if id == IDCANCEL {
        if state.placing {
            state.placing = false;
            state.status = "Placement cancelled.".into();
            state.render(dialog);
        } else {
            unsafe { DestroyWindow(dialog) };
        }
        return 1;
    }
    let notification = ((wparam >> 16) & 0xffff) as u32;
    if let Err(error) = state.command(dialog, id, notification) {
        state.status = error;
        set_text(dialog, IDC_STATUS, &state.status);
    }
    1
}

#[derive(Default)]
struct Designer {
    workspace: Option<Workspace>,
    pending: Option<Pending>,
    proposed: bool,
    form_id: Option<String>,
    preferred_form: Option<String>,
    control_id: Option<String>,
    preview: Option<Canvas>,
    placing: bool,
    testing: bool,
    status: String,
}

struct Workspace {
    store: Store,
    project: Project,
}

struct Pending {
    proposal: Proposal,
    review: Review,
}

type Result<T> = std::result::Result<T, String>;

impl Designer {
    fn open(&mut self, path: PathBuf) -> Result<()> {
        let store = Store::new(path);
        let project = store.read().map_err(display_error)?;
        self.form_id = project.forms.first().map(|form| form.id.clone());
        self.preferred_form = self.form_id.clone();
        self.control_id = None;
        self.testing = false;
        self.workspace = Some(Workspace { store, project });
        self.clear_pending();
        self.status = "Project loaded.".into();
        Ok(())
    }

    fn create(&mut self, path: PathBuf) -> Result<()> {
        let file_name = path.file_name().unwrap_or_default().to_string_lossy();
        let name = file_name
            .strip_suffix(".radform.json")
            .unwrap_or(&file_name);
        Store::new(&path)
            .initialize(&Project::new(name.into()))
            .map_err(display_error)?;
        self.open(path)?;
        self.status = "Project created.".into();
        Ok(())
    }

    fn load_proposal(&mut self, path: PathBuf) -> Result<()> {
        let proposal = Proposal::load(&path).map_err(display_error)?;
        let workspace = self
            .workspace
            .as_mut()
            .ok_or("Open a project to review proposals.")?;
        let review = workspace.store.review(&proposal).map_err(display_error)?;
        workspace.project = review.before.clone();
        self.pending = Some(Pending { proposal, review });
        self.proposed = true;
        self.status =
            "You can edit Proposed before accepting. + Added, ~ Changed, − Removed.".into();
        Ok(())
    }

    fn accept(&mut self) -> Result<()> {
        let pending = self
            .pending
            .as_ref()
            .ok_or("Open a proposal to review it.")?;
        let workspace = self.workspace.as_mut().ok_or("Open a project first.")?;
        let review = workspace
            .store
            .apply(&pending.proposal)
            .map_err(display_error)?;
        workspace.project = review.after;
        self.clear_pending();
        self.status = "Proposal accepted and saved.".into();
        Ok(())
    }

    fn clear_pending(&mut self) {
        self.pending = None;
        self.proposed = false;
        self.placing = false;
    }

    fn active_project(&self) -> Option<&Project> {
        if self.proposed {
            return self.pending.as_ref().map(|pending| &pending.review.after);
        }
        self.workspace.as_ref().map(|workspace| &workspace.project)
    }

    fn selected_form(&self) -> Option<&Form> {
        self.active_project()?.form(self.form_id.as_deref()?).ok()
    }

    fn selected_control(&self) -> Option<&Control> {
        let id = self.control_id.as_deref()?;
        self.selected_form()?
            .controls
            .iter()
            .find(|control| control.id == id)
    }

    fn command(&mut self, dialog: HWND, id: i32, notification: u32) -> Result<()> {
        match (id, notification) {
            (IDC_NEW_PROJECT, BN_CLICKED) => {
                if let Some(path) = native::choose_file(dialog, FileChoice::CreateProject)? {
                    self.create(path)?;
                }
            }
            (IDC_OPEN_PROJECT, BN_CLICKED) => {
                if let Some(path) = native::choose_file(dialog, FileChoice::OpenProject)? {
                    self.open(path)?;
                }
            }
            (IDC_RELOAD, BN_CLICKED) => {
                if let Some(workspace) = self.workspace.as_mut() {
                    workspace.project = workspace.store.read().map_err(display_error)?;
                    self.clear_pending();
                    self.status = "Reloaded the current project.".into();
                }
            }
            (IDC_OPEN_PROPOSAL, BN_CLICKED) => {
                if let Some(path) = native::choose_file(dialog, FileChoice::OpenProposal)? {
                    self.load_proposal(path)?;
                }
            }
            (IDC_ACCEPT, BN_CLICKED) => self.accept()?,
            (IDC_REJECT, BN_CLICKED) => {
                self.clear_pending();
                self.status = "Proposal rejected.".into();
            }
            (IDC_CURRENT, BN_CLICKED) => self.proposed = false,
            (IDC_PROPOSED, BN_CLICKED) => self.proposed = self.pending.is_some(),
            (IDC_FORM, CBN_SELCHANGE) => {
                let index = message(dialog, IDC_FORM, CB_GETCURSEL, 0, 0) as usize;
                self.form_id = self
                    .active_project()
                    .and_then(|project| project.forms.get(index))
                    .map(|form| form.id.clone());
                self.preferred_form = self.form_id.clone();
                self.control_id = None;
                self.placing = false;
            }
            (IDC_CONTROLS, LBN_SELCHANGE) => {
                let index = message(dialog, IDC_CONTROLS, LB_GETCURSEL, 0, 0) as usize;
                self.select_control(dialog, index);
                return Ok(());
            }
            (IDC_NEW_FORM, BN_CLICKED) => self.configure_form(dialog, true)?,
            (IDC_FORM_SETTINGS, BN_CLICKED) => self.configure_form(dialog, false)?,
            (IDC_DELETE_FORM, BN_CLICKED) => self.delete_form(dialog)?,
            (IDC_TEST_CONTROLS, BN_CLICKED) => {
                self.testing =
                    unsafe { IsDlgButtonChecked(dialog, IDC_TEST_CONTROLS) } == BST_CHECKED;
                self.status = if self.testing {
                    "Try the native controls in the canvas. Test input is temporary."
                } else {
                    "Drag a control to move it. Use its lower-right handle to resize."
                }
                .into();
            }
            (IDC_PLACE, BN_CLICKED) => {
                self.placing = !self.placing;
                self.status = if self.placing {
                    "Click the form where the new control should go. Esc cancels."
                } else {
                    "Placement cancelled."
                }
                .into();
            }
            (IDC_ADD, BN_CLICKED) => self.add(dialog, None)?,
            (IDC_REMOVE, BN_CLICKED) => {
                self.edit(
                    Action::RemoveControl {
                        form_id: self.form_id.clone().ok_or("Select a form.")?,
                        control_id: self.control_id.clone().ok_or("Select a control.")?,
                    },
                    "Remove control",
                )?;
                self.control_id = None;
            }
            (IDC_UPDATE, BN_CLICKED) => self.update(dialog)?,
            _ => return Ok(()),
        }
        self.render(dialog);
        Ok(())
    }

    fn select_control(&mut self, dialog: HWND, index: usize) {
        self.control_id = self
            .selected_form()
            .and_then(|form| form.controls.get(index))
            .map(|control| control.id.clone());
        if let Some(preview) = &self.preview {
            preview.select(self.control_id.as_ref().map(|_| index));
        }
        self.render_inspector(dialog);
    }

    fn add(&mut self, dialog: HWND, position: Option<(u16, u16)>) -> Result<()> {
        let form = self.selected_form().ok_or("Select a form.")?;
        let index = message(dialog, IDC_PALETTE, CB_GETCURSEL, 0, 0) as usize;
        let kind = *ControlKind::ALL
            .get(index)
            .ok_or("Choose a control type.")?;
        let id = (1..=form.controls.len() + 1)
            .map(|number| format!("control_{number}"))
            .find(|id| form.controls.iter().all(|control| control.id != *id))
            .ok_or("Could not find a free control ID.")?;
        let height = 14;
        let width = 90.min(form.width - 4);
        let (x, y) = position.unwrap_or_else(|| {
            let bottom = form
                .controls
                .iter()
                .map(|control| control.bounds.y + control.bounds.height)
                .max()
                .unwrap_or(0);
            (4, bottom + 4)
        });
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
                x: x.min(form.width - width),
                y: y.min(form.height - height),
                width,
                height,
            },
        };
        self.edit(
            Action::AddControl {
                form_id: form.id.clone(),
                control,
            },
            "Add control",
        )?;
        self.control_id = Some(id);
        self.placing = false;
        Ok(())
    }

    fn edit_canvas(&mut self, dialog: HWND, edit: canvas::Edit) -> Result<()> {
        match edit {
            canvas::Edit::Place { x, y } => self.add(dialog, Some((x, y))),
            canvas::Edit::ChangeBounds { index, bounds } => {
                let form = self.selected_form().ok_or("Select a form.")?;
                let mut control = form
                    .controls
                    .get(index)
                    .cloned()
                    .ok_or("Select a control.")?;
                control.bounds = bounds;
                let id = control.id.clone();
                self.edit(
                    Action::SetControl {
                        form_id: form.id.clone(),
                        control,
                    },
                    "Set control bounds",
                )?;
                self.control_id = Some(id);
                Ok(())
            }
        }
    }

    fn configure_form(&mut self, dialog: HWND, creating: bool) -> Result<()> {
        let form = if creating {
            let project = self
                .active_project()
                .ok_or("Open a project to create a form.")?;
            let (number, id) = (1..=project.forms.len() + 1)
                .map(|number| (number, format!("form_{number}")))
                .find(|(_, id)| project.forms.iter().all(|form| form.id != *id))
                .ok_or("Could not find a free form ID.")?;
            Form {
                id,
                title: format!("Form {number}"),
                width: 250,
                height: 150,
                controls: Vec::new(),
            }
        } else {
            self.selected_form().cloned().ok_or("Select a form.")?
        };
        if let Some(form) = edit_form(dialog, form, creating).map_err(|error| error.to_string())? {
            let id = form.id.clone();
            if creating {
                self.edit(Action::AddForm { form }, "Create form")?;
                self.control_id = None;
            } else {
                self.edit(
                    Action::SetForm {
                        form_id: form.id,
                        title: form.title,
                        width: form.width,
                        height: form.height,
                    },
                    "Update form settings",
                )?;
            }
            self.preferred_form = Some(id);
            self.placing = false;
        }
        Ok(())
    }

    fn delete_form(&mut self, dialog: HWND) -> Result<()> {
        let form = self.selected_form().ok_or("Select a form.")?;
        let prompt = native::wide(&format!(
            "Delete the form “{}” and its controls?",
            form.title
        ));
        let title = native::wide("Delete form");
        if unsafe {
            MessageBoxW(
                dialog,
                prompt.as_ptr(),
                title.as_ptr(),
                MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2,
            )
        } == IDYES
        {
            self.edit(
                Action::RemoveForm {
                    form_id: form.id.clone(),
                },
                "Delete form",
            )?;
            self.preferred_form = None;
            self.control_id = None;
            self.placing = false;
        }
        Ok(())
    }

    fn update(&mut self, dialog: HWND) -> Result<()> {
        let form_id = self.form_id.clone().ok_or("Select a form.")?;
        let mut control = self
            .selected_control()
            .cloned()
            .ok_or("Select a control.")?;
        control.text = text(dialog, IDC_TEXT);
        let handler = text(dialog, IDC_HANDLER).trim().to_owned();
        control.handler = (!handler.is_empty()).then_some(handler);
        control.bounds = Bounds {
            x: number(dialog, IDC_X, "X")?,
            y: number(dialog, IDC_Y, "Y")?,
            width: number(dialog, IDC_WIDTH, "Width")?,
            height: number(dialog, IDC_HEIGHT, "Height")?,
        };
        self.edit(Action::SetControl { form_id, control }, "Update control")
    }

    fn edit(&mut self, action: Action, description: &str) -> Result<()> {
        if self.testing {
            return Err("Turn off Test controls to edit the form.".into());
        }
        let workspace = self
            .workspace
            .as_mut()
            .ok_or("Open a project to edit it.")?;
        if let Some(pending) = &mut self.pending {
            if !self.proposed {
                return Err("Switch to Proposed to edit the changes under review.".into());
            }
            let mut proposal = pending.proposal.clone();
            proposal.actions.push(action);
            let review = workspace.store.review(&proposal).map_err(display_error)?;
            *pending = Pending { proposal, review };
            self.status =
                "Proposal updated. Accept to save or reject to discard these changes.".into();
            return Ok(());
        }
        let proposal = Proposal {
            version: PROPOSAL_VERSION,
            base_revision: revision(&workspace.project),
            description: description.into(),
            actions: vec![action],
        };
        workspace.project = workspace
            .store
            .apply(&proposal)
            .map_err(display_error)?
            .after;
        self.status = "Changes saved.".into();
        Ok(())
    }

    fn render(&mut self, dialog: HWND) {
        let loaded = self.workspace.is_some();
        let reviewing = self.pending.is_some();
        for id in [IDC_RELOAD, IDC_OPEN_PROPOSAL] {
            enable(dialog, id, loaded);
        }
        for id in [IDC_CURRENT, IDC_PROPOSED, IDC_ACCEPT, IDC_REJECT] {
            enable(dialog, id, reviewing);
        }
        let checked = if self.proposed {
            IDC_PROPOSED
        } else {
            IDC_CURRENT
        };
        unsafe { CheckRadioButton(dialog, IDC_CURRENT, IDC_PROPOSED, checked) };
        if let Some(workspace) = &self.workspace {
            set_text(
                dialog,
                IDC_PROJECT_PATH,
                &workspace.store.path().display().to_string(),
            );
        }
        let summary = self.pending.as_ref().map(|pending| {
            format!(
                "{} edits · {}",
                pending.proposal.actions.len(),
                pending.proposal.description.replace(['\n', '\r'], " ")
            )
        });
        set_text(
            dialog,
            IDC_PROPOSAL_SUMMARY,
            summary.as_deref().unwrap_or(""),
        );

        message(dialog, IDC_FORM, CB_RESETCONTENT, 0, 0);
        let mut selection = 0;
        let mut form_id = None;
        if let Some(project) = self.active_project() {
            for (index, form) in project.forms.iter().enumerate() {
                push_string(dialog, IDC_FORM, CB_ADDSTRING, &form.title);
                if index == 0 || self.preferred_form.as_ref() == Some(&form.id) {
                    selection = index;
                    form_id = Some(form.id.clone());
                }
            }
            message(dialog, IDC_FORM, CB_SETCURSEL, selection, 0);
        }
        self.form_id = form_id;

        message(dialog, IDC_CONTROLS, LB_RESETCONTENT, 0, 0);
        let mut control_id = None;
        if let Some(form) = self.selected_form() {
            set_text(dialog, IDC_FORM_NAME, &form.title);
            for (index, control) in form.controls.iter().enumerate() {
                let label = if control.text.is_empty() {
                    &control.id
                } else {
                    &control.text
                };
                let marker = self.change_marker(&form.id, control);
                push_string(
                    dialog,
                    IDC_CONTROLS,
                    LB_ADDSTRING,
                    &format!("{marker}{}  |  {label}", control.kind.label()),
                );
                if self.control_id.as_ref() == Some(&control.id) {
                    message(dialog, IDC_CONTROLS, LB_SETCURSEL, index, 0);
                    control_id = Some(control.id.clone());
                }
            }
        } else {
            set_text(dialog, IDC_FORM_NAME, "");
        }
        self.control_id = control_id;
        let editable = loaded && !self.testing && (!reviewing || self.proposed);
        self.placing &= editable;
        for id in [
            IDC_ADD,
            IDC_PLACE,
            IDC_PALETTE,
            IDC_NEW_FORM,
            IDC_FORM_SETTINGS,
        ] {
            enable(dialog, id, editable);
        }
        enable(
            dialog,
            IDC_DELETE_FORM,
            editable
                && self
                    .active_project()
                    .is_some_and(|project| project.forms.len() > 1),
        );
        enable(dialog, IDC_TEST_CONTROLS, loaded);
        set_text(
            dialog,
            IDC_PLACE,
            if self.placing { "Cancel" } else { "&Place" },
        );
        unsafe {
            CheckDlgButton(
                dialog,
                IDC_TEST_CONTROLS,
                if self.testing {
                    BST_CHECKED
                } else {
                    BST_UNCHECKED
                },
            )
        };
        self.render_inspector(dialog);
        self.render_preview(dialog);
        set_text(dialog, IDC_STATUS, &self.status);
    }

    fn change_marker(&self, form_id: &str, control: &Control) -> &'static str {
        let Some(pending) = &self.pending else {
            return "";
        };
        let other = if self.proposed {
            &pending.review.before
        } else {
            &pending.review.after
        };
        let matching = other.form(form_id).ok().and_then(|form| {
            form.controls
                .iter()
                .find(|candidate| candidate.id == control.id)
        });
        match matching {
            None if self.proposed => "+  ",
            None => "−  ",
            Some(candidate) if candidate != control => "~  ",
            Some(_) => "",
        }
    }

    fn render_inspector(&self, dialog: HWND) {
        let control = self.selected_control();
        let editable =
            control.is_some() && !self.testing && (self.pending.is_none() || self.proposed);
        for id in [
            IDC_TEXT,
            IDC_X,
            IDC_Y,
            IDC_WIDTH,
            IDC_HEIGHT,
            IDC_HANDLER,
            IDC_UPDATE,
            IDC_REMOVE,
        ] {
            enable(dialog, id, editable);
        }
        if let Some(control) = control {
            set_text(dialog, IDC_CONTROL_ID, &control.id);
            set_text(dialog, IDC_TEXT, &control.text);
            for (id, value) in [
                (IDC_X, control.bounds.x),
                (IDC_Y, control.bounds.y),
                (IDC_WIDTH, control.bounds.width),
                (IDC_HEIGHT, control.bounds.height),
            ] {
                set_text(dialog, id, &value.to_string());
            }
            set_text(
                dialog,
                IDC_HANDLER,
                control.handler.as_deref().unwrap_or(""),
            );
        } else {
            for id in [
                IDC_CONTROL_ID,
                IDC_TEXT,
                IDC_X,
                IDC_Y,
                IDC_WIDTH,
                IDC_HEIGHT,
                IDC_HANDLER,
            ] {
                set_text(dialog, id, "");
            }
        }
        let event = control.and_then(|control| control.kind.event());
        show(dialog, IDC_HANDLER, event.is_some());
        show(dialog, IDC_EVENT_LABEL, event.is_some());
        if let Some(event) = event {
            set_text(dialog, IDC_EVENT_LABEL, &format!("Handler · {event}"));
        }
    }

    fn render_preview(&mut self, dialog: HWND) {
        let Some(form) = self.selected_form() else {
            self.preview = None;
            return;
        };
        let mode = if self.testing {
            canvas::Mode::Test
        } else if self.placing {
            canvas::Mode::Place
        } else if self.pending.is_some() && !self.proposed {
            canvas::Mode::Inspect
        } else {
            canvas::Mode::Edit
        };
        match Canvas::new(item(dialog, IDC_PREVIEW), form, mode) {
            Ok(preview) => {
                let index = form
                    .controls
                    .iter()
                    .position(|control| Some(&control.id) == self.control_id.as_ref());
                preview.select(index);
                self.preview = Some(preview);
            }
            Err(error) => {
                self.preview = None;
                self.status = format!("Could not render the native preview: {error}");
            }
        }
    }
}

fn display_error(error: radrust_core::Error) -> String {
    error.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::Foundation::{POINT, RECT};
    use windows_sys::Win32::Graphics::Gdi::MapWindowPoints;

    #[test]
    fn native_designer_reviews_a_proposal_and_saves_manual_edits() {
        let directory = tempfile::tempdir().unwrap();
        let project_path = directory.path().join("review.radform.json");
        let proposal_path = directory.path().join("proposal.json");
        let project = Project::new("Review form".into());
        let store = Store::new(&project_path);
        store.initialize(&project).unwrap();
        let proposal = Proposal {
            version: PROPOSAL_VERSION,
            base_revision: revision(&project),
            description: "Add the report button".into(),
            actions: vec![Action::AddControl {
                form_id: "main".into(),
                control: Control {
                    id: "report".into(),
                    kind: ControlKind::Button,
                    text: "Report".into(),
                    bounds: Bounds {
                        x: 8,
                        y: 8,
                        width: 70,
                        height: 15,
                    },
                    handler: None,
                },
            }],
        };
        std::fs::write(&proposal_path, serde_json::to_vec(&proposal).unwrap()).unwrap();
        let state = RefCell::new(Designer::default());
        state.borrow_mut().open(project_path).unwrap();
        let dialog = create_window(&state).unwrap();
        let command = |id, notification| unsafe {
            SendMessageW(
                dialog,
                WM_COMMAND,
                id as usize | ((notification as usize) << 16),
                0,
            )
        };

        state
            .borrow_mut()
            .load_proposal(proposal_path.clone())
            .unwrap();
        state.borrow_mut().render(dialog);
        assert_eq!(message(dialog, IDC_CONTROLS, LB_GETCOUNT, 0, 0), 1);
        let preview = canvas_handle(&state);
        let button = item(preview, 1000);
        assert!(!button.is_null());
        let mut class = [0; 32];
        let length = unsafe { GetClassNameW(button, class.as_mut_ptr(), class.len() as i32) };
        assert_eq!(
            String::from_utf16_lossy(&class[..length as usize]).to_lowercase(),
            "button"
        );
        assert_eq!(text(preview, 1000), "Report");
        assert_eq!(store.read().unwrap(), project);

        command(IDC_CURRENT, BN_CLICKED);
        assert_eq!(message(dialog, IDC_CONTROLS, LB_GETCOUNT, 0, 0), 0);
        command(IDC_REJECT, BN_CLICKED);
        assert_eq!(store.read().unwrap(), project);

        state.borrow_mut().load_proposal(proposal_path).unwrap();
        state.borrow_mut().render(dialog);
        let button = item(canvas_handle(&state), 1000);
        unsafe { SendMessageW(button, WM_LBUTTONDOWN, 0, 0) };
        set_text(dialog, IDC_TEXT, "Generate report");
        command(IDC_UPDATE, BN_CLICKED);
        assert_eq!(text(canvas_handle(&state), 1000), "Generate report");
        assert_eq!(store.read().unwrap(), project);
        command(IDC_ACCEPT, BN_CLICKED);
        assert_eq!(
            store.read().unwrap().forms[0].controls[0].text,
            "Generate report"
        );
        let button = item(canvas_handle(&state), 1000);
        unsafe { SendMessageW(button, WM_LBUTTONDOWN, 0, 0) };
        assert_eq!(text(dialog, IDC_CONTROL_ID), "report");
        set_text(dialog, IDC_TEXT, "Create report");
        set_text(dialog, IDC_HANDLER, "report::create");
        command(IDC_UPDATE, BN_CLICKED);

        let saved = store.read().unwrap();
        assert_eq!(saved.forms[0].controls[0].text, "Create report");
        assert_eq!(
            saved.forms[0].controls[0].handler.as_deref(),
            Some("report::create")
        );
        assert_eq!(text(canvas_handle(&state), 1000), "Create report");
        unsafe { DestroyWindow(dialog) };
    }

    fn canvas_handle(state: &RefCell<Designer>) -> HWND {
        state.borrow().preview.as_ref().unwrap().handle()
    }

    #[test]
    fn canvas_gestures_save_bounds_and_test_controls_without_mutating_the_form() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("canvas.radform.json");
        let store = Store::new(&path);
        store.initialize(&Project::new("Canvas".into())).unwrap();
        let state = RefCell::new(Designer::default());
        state.borrow_mut().open(path).unwrap();
        let dialog = create_window(&state).unwrap();
        let click = |id| unsafe { SendMessageW(dialog, WM_COMMAND, id as usize, 0) };
        message(dialog, IDC_PALETTE, CB_SETCURSEL, 3, 0);
        click(IDC_PLACE);
        let canvas = canvas_handle(&state);
        let place = pixels(canvas, 20, 25);
        unsafe { SendMessageW(canvas, WM_LBUTTONDOWN, 1, mouse_parameters(place)) };
        assert!(store.read().unwrap().forms[0].controls.is_empty());
        dispatch_canvas_edit(dialog);
        let added = store.read().unwrap().forms[0].controls[0].clone();
        assert_eq!(added.kind, ControlKind::Checkbox);
        assert_eq!((added.bounds.x, added.bounds.y), (20, 25));

        let press = pixels(canvas_handle(&state), 25, 30);
        let release = pixels(canvas_handle(&state), 45, 50);
        drag_control(&state, press, release);
        assert_eq!(store.read().unwrap().forms[0].controls[0], added);
        dispatch_canvas_edit(dialog);
        let moved = store.read().unwrap().forms[0].controls[0].clone();
        assert_eq!((moved.bounds.x, moved.bounds.y), (40, 45));
        assert_eq!((moved.bounds.width, moved.bounds.height), (90, 14));

        let canvas = canvas_handle(&state);
        let corner = pixels(canvas, 130, 59);
        let delta = pixels(canvas, 12, 8);
        drag_control(
            &state,
            POINT {
                x: corner.x - 4,
                y: corner.y - 4,
            },
            POINT {
                x: corner.x + delta.x - 4,
                y: corner.y + delta.y - 4,
            },
        );
        dispatch_canvas_edit(dialog);
        let designed = store.read().unwrap();
        assert_eq!(
            designed.forms[0].controls[0].bounds,
            Bounds {
                x: 40,
                y: 45,
                width: 102,
                height: 22
            }
        );

        unsafe { CheckDlgButton(dialog, IDC_TEST_CONTROLS, BST_CHECKED) };
        click(IDC_TEST_CONTROLS);
        let canvas = canvas_handle(&state);
        let checkbox = item(canvas, 1000);
        unsafe { SendMessageW(checkbox, BM_CLICK, 0, 0) };
        assert_eq!(
            message(canvas, 1000, BM_GETCHECK, 0, 0),
            BST_CHECKED as isize
        );
        assert_eq!(store.read().unwrap(), designed);
        unsafe { CheckDlgButton(dialog, IDC_TEST_CONTROLS, BST_UNCHECKED) };
        click(IDC_TEST_CONTROLS);
        assert_eq!(
            message(canvas_handle(&state), 1000, BM_GETCHECK, 0, 0),
            BST_UNCHECKED as isize
        );
        unsafe { DestroyWindow(dialog) };
    }

    fn pixels(dialog: HWND, x: i32, y: i32) -> POINT {
        let mut rectangle = RECT {
            left: x,
            top: y,
            right: 0,
            bottom: 0,
        };
        assert_ne!(unsafe { MapDialogRect(dialog, &mut rectangle) }, 0);
        POINT {
            x: rectangle.left,
            y: rectangle.top,
        }
    }

    fn mouse_parameters(point: POINT) -> isize {
        (u32::from(point.x as u16) | (u32::from(point.y as u16) << 16)) as isize
    }

    fn drag_control(state: &RefCell<Designer>, press: POINT, release: POINT) {
        let canvas = canvas_handle(state);
        let control = item(canvas, 1000);
        for (msg, mut point, buttons) in [
            (WM_LBUTTONDOWN, press, 1),
            (WM_MOUSEMOVE, release, 1),
            (WM_LBUTTONUP, release, 0),
        ] {
            unsafe {
                MapWindowPoints(canvas, control, &mut point, 1);
                SendMessageW(control, msg, buttons, mouse_parameters(point));
            }
        }
    }

    fn dispatch_canvas_edit(dialog: HWND) {
        let mut event = MSG::default();
        unsafe {
            assert_ne!(
                PeekMessageW(
                    &mut event,
                    dialog,
                    canvas::COMMIT,
                    canvas::COMMIT,
                    PM_REMOVE
                ),
                0
            );
            DispatchMessageW(&event);
        }
    }
}
