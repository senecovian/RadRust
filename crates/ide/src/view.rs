use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use radrust_core::{Action, Bounds, Control, ControlKind, Form, win32};
use rfd::{FileDialog, MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};
use slint::language::StandardListViewItem;
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::session::{Result, Session};
use crate::{Document, GesturePreview, Shape, Workbench};

pub fn connect(ui: &Workbench, session: Session) {
    let state = Rc::new(RefCell::new(session));
    let document = ui.global::<Document>();
    document.set_palette(model(
        std::iter::once("Pointer")
            .chain(ControlKind::ALL.into_iter().map(ControlKind::label))
            .map(row),
    ));
    refresh(ui, &state.borrow());

    macro_rules! action {
        ($handler:ident, |$session:ident, $ui:ident $(, $arg:ident)*| $body:expr) => {{
            let state = state.clone();
            let weak = ui.as_weak();
            document.$handler(move |$($arg),*| {
                if let Some(workbench) = weak.upgrade() {
                    run_action(&workbench, &state, |$ui, $session| $body);
                }
            });
        }};
    }

    action!(on_start_project, |session, ui| {
        if let Some(path) = FileDialog::new()
            .set_title("Create RadRust project")
            .set_file_name("Untitled.radform.json")
            .add_filter("RadRust project", &["json"])
            .save_file()
        {
            session.create(path)?;
            ui.set_workspace_tab(0);
            ui.set_inspector_tab(0);
        }
        Ok(())
    });
    action!(on_open_project, |session, ui| {
        if let Some(path) = FileDialog::new()
            .set_title("Open RadRust project")
            .add_filter("RadRust project", &["json"])
            .pick_file()
        {
            session.open(path)?;
            ui.set_workspace_tab(0);
            ui.set_inspector_tab(0);
        }
        Ok(())
    });
    action!(on_reload, |session, _ui| session.reload());
    action!(on_export_resource, |session, _ui| {
        let form = session.form().ok_or("Select a form to export.")?;
        if let Some(path) = FileDialog::new()
            .set_title("Export Win32 dialog resource")
            .set_file_name(format!("{}.rc", form.id))
            .add_filter("Win32 resource", &["rc"])
            .save_file()
        {
            let resource = win32::resource(form).map_err(|error| error.to_string())?;
            std::fs::write(&path, resource)
                .map_err(|error| format!("{}: {error}", path.display()))?;
            session.status = format!("Exported {}.", path.display());
        }
        Ok(())
    });
    action!(on_open_proposal, |session, ui| {
        if let Some(path) = FileDialog::new()
            .set_title("Open RadRust proposal")
            .add_filter("Proposal", &["json"])
            .pick_file()
        {
            session.open_proposal(&path)?;
            ui.set_workspace_tab(0);
            ui.set_inspector_tab(2);
        }
        Ok(())
    });
    action!(on_compare, |session, _ui, proposed| {
        session.compare(proposed);
        Ok(())
    });
    action!(on_accept_proposal, |session, ui| {
        session.accept()?;
        ui.set_inspector_tab(0);
        Ok(())
    });
    action!(on_reject_proposal, |session, ui| {
        session.reject();
        ui.set_inspector_tab(0);
        Ok(())
    });
    action!(on_select_form, |session, _ui, index| {
        if let Some(id) = session
            .project()
            .and_then(|project| project.forms.get(index as usize))
            .map(|form| form.id.clone())
        {
            session.select_form(id);
        }
        Ok(())
    });
    action!(on_select_control, |session, _ui, index| {
        if let Some(id) = session
            .form()
            .and_then(|form| form.controls.get(index as usize))
            .map(|control| control.id.clone())
        {
            session.select_control(id);
        }
        Ok(())
    });
    action!(on_new_form, |session, ui| {
        session.new_form()?;
        ui.set_inspector_tab(0);
        ui.set_workspace_tab(0);
        Ok(())
    });
    action!(on_remove_item, |session, _ui| {
        if session.control().is_some() || remove_form_confirmed(session.form()) {
            session.remove()?;
        }
        Ok(())
    });
    action!(on_arm_tool, |session, _ui, index| {
        if let Some(kind) = ControlKind::ALL.get(index as usize) {
            session.arm_tool(*kind);
        } else {
            session.cancel_gesture();
            session.status = "Pointer selected.".into();
        }
        Ok(())
    });
    action!(on_apply_properties, |session, ui| apply_properties(
        &ui.global::<Document>(),
        session
    ));
    action!(on_apply_event, |session, ui| apply_event(
        &ui.global::<Document>(),
        session
    ));
    action!(on_pointer_start, |session, ui, x, y, grip| {
        session.pointer_start(x, y, grip)?;
        if ui.get_inspector_tab() == 2 {
            ui.set_inspector_tab(0);
        }
        Ok(())
    });
    action!(on_pointer_end, |session, _ui, x, y| session
        .pointer_end(x, y));
    action!(on_cancel_gesture, |session, _ui| {
        session.cancel_gesture();
        session.status = "Design selection ready.".into();
        Ok(())
    });
    action!(on_nudge, |session, _ui, x, y| session.nudge(x, y));

    let weak = ui.as_weak();
    document.on_pointer_move(move |x, y| {
        if let Some(ui) = weak.upgrade()
            && let Ok(session) = state.try_borrow()
        {
            let gesture = session
                .pointer_bounds(x, y)
                .map(|(id, bounds)| GesturePreview {
                    node: id.into(),
                    left: i32::from(bounds.x),
                    top: i32::from(bounds.y),
                    span_x: i32::from(bounds.width),
                    span_y: i32::from(bounds.height),
                });
            ui.global::<Document>()
                .set_gesture(gesture.unwrap_or_default());
        }
    });
}

fn refresh(ui: &Workbench, session: &Session) {
    let doc = ui.global::<Document>();
    let project = session.project();
    let form = session.form();
    let control = session.control();
    doc.set_loaded(project.is_some());
    doc.set_editable(session.editable());
    doc.set_reviewing(session.review().is_some());
    doc.set_proposed(session.proposed);
    doc.set_has_selection(control.is_some());
    doc.set_has_event(control.and_then(|control| control.kind.event()).is_some());
    doc.set_multiple_forms(project.is_some_and(|project| project.forms.len() > 1));
    doc.set_placing(
        session
            .tool
            .and_then(|kind| ControlKind::ALL.iter().position(|item| *item == kind))
            .map_or(-1, |index| index as i32),
    );
    doc.set_project_name(project.map_or("", |project| &project.name).into());
    doc.set_file_name(
        session
            .path()
            .and_then(Path::file_name)
            .map(|name| name.to_string_lossy())
            .unwrap_or_default()
            .as_ref()
            .into(),
    );
    doc.set_status(session.status.as_str().into());
    doc.set_proposal_summary(
        session
            .review()
            .map_or("", |review| &review.description)
            .into(),
    );
    doc.set_gesture(GesturePreview::default());
    doc.set_forms(model(
        project
            .into_iter()
            .flat_map(|project| &project.forms)
            .map(|item| row(item.title.as_str())),
    ));
    doc.set_form_index(
        project
            .zip(form)
            .and_then(|(project, form)| project.forms.iter().position(|item| item.id == form.id))
            .map_or(-1, |index| index as i32),
    );
    doc.set_control_index(
        form.zip(control)
            .and_then(|(form, control)| form.controls.iter().position(|item| item.id == control.id))
            .map_or(-1, |index| index as i32),
    );
    doc.set_outline(model(form.into_iter().flat_map(|form| {
        form.controls.iter().map(|item| {
            let label = if item.text.is_empty() {
                &item.id
            } else {
                &item.text
            };
            let marker = change_marker(session, form, item);
            if marker.is_empty() {
                row(label.as_str())
            } else {
                row(format!("{marker} {label}"))
            }
        })
    })));
    doc.set_controls(model(form.into_iter().flat_map(|form| &form.controls).map(
        |item| {
            Shape {
                node: item.id.as_str().into(),
                caption: item.text.as_str().into(),
                kind: ControlKind::ALL
                    .iter()
                    .position(|kind| *kind == item.kind)
                    .unwrap_or_default() as i32,
                left: i32::from(item.bounds.x),
                top: i32::from(item.bounds.y),
                span_x: i32::from(item.bounds.width),
                span_y: i32::from(item.bounds.height),
                selected: control.is_some_and(|control| control.id == item.id),
            }
        },
    )));
    doc.set_changes(model(changes(session)));
    if let Some(form) = form {
        doc.set_form_width(form.width.into());
        doc.set_form_height(form.height.into());
        doc.set_form_title(form.title.as_str().into());
        doc.set_source(
            serde_json::to_string_pretty(form)
                .unwrap_or_default()
                .into(),
        );
        doc.set_node_name(
            control
                .map_or(form.id.as_str(), |control| control.id.as_str())
                .into(),
        );
        doc.set_node_kind(
            control
                .map_or("Form", |control| control.kind.label())
                .into(),
        );
        doc.set_edit_text(
            control
                .map_or(form.title.as_str(), |control| control.text.as_str())
                .into(),
        );
        doc.set_edit_width(
            control
                .map_or(form.width, |control| control.bounds.width)
                .to_string()
                .into(),
        );
        doc.set_edit_height(
            control
                .map_or(form.height, |control| control.bounds.height)
                .to_string()
                .into(),
        );
        doc.set_edit_x(
            control
                .map_or(0, |control| control.bounds.x)
                .to_string()
                .into(),
        );
        doc.set_edit_y(
            control
                .map_or(0, |control| control.bounds.y)
                .to_string()
                .into(),
        );
        doc.set_event_name(
            control
                .and_then(|control| control.kind.event())
                .unwrap_or_default()
                .into(),
        );
        doc.set_handler(
            control
                .and_then(|control| control.handler.as_deref())
                .unwrap_or_default()
                .into(),
        );
    } else {
        doc.set_source(Default::default());
    }
}

fn run_action(
    ui: &Workbench,
    state: &RefCell<Session>,
    action: impl FnOnce(&Workbench, &mut Session) -> Result<()>,
) {
    if let Ok(mut session) = state.try_borrow_mut() {
        if let Err(error) = action(ui, &mut session) {
            session.status = error;
        }
        refresh(ui, &session);
    }
}

fn model<T: Clone + 'static>(rows: impl IntoIterator<Item = T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(rows.into_iter().collect::<Vec<_>>()))
}

fn row(text: impl Into<slint::SharedString>) -> StandardListViewItem {
    StandardListViewItem::from(text.into())
}

fn change_marker(session: &Session, form: &Form, control: &Control) -> &'static str {
    let Some(review) = session.review() else {
        return "";
    };
    let other = if session.proposed {
        &review.before
    } else {
        &review.after
    };
    match other
        .form(&form.id)
        .ok()
        .and_then(|form| form.controls.iter().find(|other| other.id == control.id))
    {
        None if session.proposed => "+",
        None => "−",
        Some(other) if other != control => "~",
        _ => "",
    }
}

fn changes(session: &Session) -> Vec<StandardListViewItem> {
    let Some(review) = session.review() else {
        return vec![];
    };
    let mut changes = vec![];
    let mut add = |title: &str, detail: &str| changes.push(row(format!("{title} — {detail}")));
    for form in &review.after.forms {
        let Ok(before) = review.before.form(&form.id) else {
            add(&form.title, "Form added");
            continue;
        };
        if (form.title.as_str(), form.width, form.height)
            != (before.title.as_str(), before.width, before.height)
        {
            add(&form.title, "Form properties changed");
        }
        for control in &form.controls {
            match before.controls.iter().find(|item| item.id == control.id) {
                None => add(&control.id, "Added"),
                Some(item) if item != control => add(&control.id, "Changed"),
                _ => {}
            }
        }
        for control in &before.controls {
            if form.controls.iter().all(|after| after.id != control.id) {
                add(&control.id, "Removed");
            }
        }
        if before.controls.len() == form.controls.len()
            && before
                .controls
                .iter()
                .map(|item| &item.id)
                .ne(form.controls.iter().map(|item| &item.id))
            && before
                .controls
                .iter()
                .all(|item| form.controls.iter().any(|after| after.id == item.id))
        {
            add(&form.title, "Control order changed");
        }
    }
    for form in &review.before.forms {
        if review.after.form(&form.id).is_err() {
            add(&form.title, "Form removed");
        }
    }
    changes
}

fn apply_properties(doc: &Document<'_>, session: &mut Session) -> Result<()> {
    let form_id = session.form().ok_or("Select a form.")?.id.clone();
    let parse = |text: slint::SharedString, name: &str| {
        text.as_str()
            .trim()
            .parse::<u16>()
            .map_err(|_| format!("Enter a whole number for {name}."))
    };
    let width = parse(doc.get_edit_width(), "Width")?;
    let height = parse(doc.get_edit_height(), "Height")?;
    if let Some(mut control) = session.control().cloned() {
        control.text = doc.get_edit_text().into();
        control.bounds = Bounds {
            x: parse(doc.get_edit_x(), "X")?,
            y: parse(doc.get_edit_y(), "Y")?,
            width,
            height,
        };
        return session.edit(
            Action::SetControl { form_id, control },
            "Control properties updated",
        );
    }
    session.edit(
        Action::SetForm {
            form_id,
            title: doc.get_edit_text().into(),
            width,
            height,
        },
        "Form properties updated",
    )
}

fn apply_event(doc: &Document<'_>, session: &mut Session) -> Result<()> {
    let form_id = session.form().ok_or("Select a form.")?.id.clone();
    let mut control = session
        .control()
        .cloned()
        .ok_or("Select a control with an event.")?;
    let handler = doc.get_handler().trim().to_owned();
    control.handler = (!handler.is_empty()).then_some(handler);
    session.edit(
        Action::SetControl { form_id, control },
        "Event binding updated",
    )
}

fn remove_form_confirmed(form: Option<&Form>) -> bool {
    form.is_some_and(|form| {
        MessageDialog::new()
            .set_title("Remove form")
            .set_description(format!("Remove “{}” and its controls?", form.title))
            .set_level(MessageLevel::Warning)
            .set_buttons(MessageButtons::YesNo)
            .show()
            == MessageDialogResult::Yes
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use radrust_core::Store;
    use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
    use slint::platform::{
        Platform, PlatformError, PointerEventButton, WindowAdapter, WindowEvent,
    };
    use slint::{LogicalPosition, Model, PhysicalSize, Rgb8Pixel};
    use std::cell::Cell;
    use std::time::Duration;

    struct Offscreen {
        window: Rc<MinimalSoftwareWindow>,
        time: Rc<Cell<Duration>>,
    }

    impl Platform for Offscreen {
        fn create_window_adapter(
            &self,
        ) -> std::result::Result<Rc<dyn WindowAdapter>, PlatformError> {
            Ok(self.window.clone())
        }

        fn duration_since_start(&self) -> Duration {
            self.time.get()
        }
    }

    #[test]
    fn workbench_reviews_and_edits_real_form_files() {
        let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        let time = Rc::new(Cell::new(Duration::ZERO));
        slint::platform::set_platform(Box::new(Offscreen {
            window: window.clone(),
            time: time.clone(),
        }))
        .unwrap();
        let directory = tempfile::tempdir().unwrap();
        let project_path = directory.path().join("workbench.radform.json");
        let original = include_bytes!("../../../examples/support-request.radform.json");
        std::fs::write(&project_path, original).unwrap();
        let proposal = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../examples/support-request.proposal.json");
        let mut session = Session::default();
        session.open(project_path.clone()).unwrap();
        session.open_proposal(&proposal).unwrap();

        let ui = Workbench::new().unwrap();
        connect(&ui, session);
        ui.show().unwrap();
        let doc = ui.global::<Document>();

        doc.invoke_compare(false);
        doc.invoke_select_control(4);
        assert_eq!(doc.get_controls().row_count(), 5);
        assert!(!doc.get_editable());

        ui.set_inspector_tab(2);
        doc.invoke_compare(true);
        assert_eq!(doc.get_controls().row_count(), 6);
        assert_eq!(doc.get_changes().row_count(), 2);
        render(&window, &time, 1380, 830, "review");

        doc.invoke_pointer_start(168.0, 125.0, 3.25);
        doc.invoke_pointer_move(178.0, 131.0);
        assert_eq!(doc.get_gesture().left, 169);
        doc.invoke_pointer_end(178.0, 131.0);
        doc.set_edit_text("Send support request".into());
        doc.invoke_apply_properties();
        assert_eq!(std::fs::read(&project_path).unwrap(), original);
        doc.invoke_accept_proposal();
        let store = Store::new(&project_path);
        let saved = store.read().unwrap();
        assert_eq!(saved.forms[0].controls[4].text, "Send support request");
        assert_eq!(saved.forms[0].controls[4].bounds.x, 169);
        let board = render(&window, &time, 1380, 830, "design");
        let press = LogicalPosition::new(board.x + 185.0 * 2.15, board.y + 26.0 + 131.0 * 2.15);
        let release = LogicalPosition::new(press.x + 21.5, press.y);
        ui.window()
            .dispatch_event(WindowEvent::PointerMoved { position: press });
        ui.window().dispatch_event(WindowEvent::PointerPressed {
            position: press,
            button: PointerEventButton::Left,
        });
        ui.window()
            .dispatch_event(WindowEvent::PointerMoved { position: release });
        let moved_to = doc.get_gesture().left;
        assert!((170..=180).contains(&moved_to));
        ui.window().dispatch_event(WindowEvent::PointerReleased {
            position: release,
            button: PointerEventButton::Left,
        });
        assert_eq!(
            i32::from(store.read().unwrap().forms[0].controls[4].bounds.x),
            moved_to
        );

        doc.invoke_new_form();
        doc.invoke_arm_tool(2);
        doc.invoke_pointer_start(10.0, 20.0, 3.25);
        assert_eq!(doc.get_forms().row_count(), 2);
        assert_eq!(doc.get_controls().row_count(), 1);
        assert_eq!(store.read().unwrap().forms[1].controls[0].bounds.y, 20);
        doc.set_handler("settings::save".into());
        doc.invoke_apply_event();
        assert_eq!(
            store.read().unwrap().forms[1].controls[0]
                .handler
                .as_deref(),
            Some("settings::save")
        );
        doc.invoke_select_form(0);
        doc.invoke_select_control(4);
        render(&window, &time, 1024, 640, "compact");
    }

    fn render(
        window: &MinimalSoftwareWindow,
        time: &Cell<Duration>,
        width: u32,
        height: u32,
        name: &str,
    ) -> LogicalPosition {
        window.set_size(PhysicalSize::new(width, height));
        let mut pixels = vec![Rgb8Pixel::default(); (width * height) as usize];
        window.window().request_redraw();
        window.draw_if_needed(|renderer| {
            renderer.render(&mut pixels, width as usize);
        });
        time.set(time.get() + Duration::from_millis(250));
        slint::platform::update_timers_and_animations();
        window.window().request_redraw();
        assert!(window.draw_if_needed(|renderer| {
            renderer.render(&mut pixels, width as usize);
        }));
        // The themed frame and light form should both be visible in the rendered workspace.
        assert!(
            pixels
                .iter()
                .any(|pixel| pixel.r < 80 && pixel.r == pixel.g && pixel.g == pixel.b)
        );
        assert!(
            pixels
                .iter()
                .any(|pixel| pixel.r == 244 && pixel.g == 244 && pixel.b == 244)
        );
        let board = pixels
            .chunks_exact(width as usize)
            .enumerate()
            .find_map(|(y, line)| {
                let mut run = 0;
                for (x, pixel) in line.iter().enumerate() {
                    if (pixel.r, pixel.g, pixel.b) == (228, 228, 228) {
                        run += 1;
                        if run == 200 {
                            return Some(LogicalPosition::new((x + 1 - run) as f32, y as f32));
                        }
                    } else {
                        run = 0;
                    }
                }
                None
            })
            .expect("rendered form title bar");
        if let Some(directory) = std::env::var_os("RADRUST_IDE_TEST_FRAMES") {
            let directory = std::path::PathBuf::from(directory);
            std::fs::create_dir_all(&directory).unwrap();
            let bytes: Vec<_> = pixels
                .into_iter()
                .flat_map(|pixel| [pixel.r, pixel.g, pixel.b])
                .collect();
            image::save_buffer(
                directory.join(format!("{name}.png")),
                &bytes,
                width,
                height,
                image::ColorType::Rgb8,
            )
            .unwrap();
        }
        board
    }
}
