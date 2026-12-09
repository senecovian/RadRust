package org.radrust.designer;

import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.intellij.diff.DiffContentFactory;
import com.intellij.diff.DiffManager;
import com.intellij.diff.requests.SimpleDiffRequest;
import com.intellij.openapi.application.ApplicationManager;
import com.intellij.openapi.command.WriteCommandAction;
import com.intellij.openapi.editor.Document;
import com.intellij.openapi.editor.event.DocumentEvent;
import com.intellij.openapi.editor.event.DocumentListener;
import com.intellij.openapi.fileChooser.FileChooser;
import com.intellij.openapi.fileChooser.FileChooserDescriptorFactory;
import com.intellij.openapi.fileEditor.FileDocumentManager;
import com.intellij.openapi.fileEditor.FileEditor;
import com.intellij.openapi.fileEditor.FileEditorState;
import com.intellij.openapi.project.Project;
import com.intellij.openapi.ui.Messages;
import com.intellij.openapi.util.UserDataHolderBase;
import com.intellij.openapi.vfs.VirtualFile;
import com.intellij.ui.JBSplitter;
import com.intellij.ui.components.JBLabel;
import com.intellij.ui.components.JBList;
import com.intellij.ui.components.JBScrollPane;
import com.intellij.ui.table.JBTable;
import com.intellij.util.ui.JBUI;
import java.awt.BorderLayout;
import java.awt.FlowLayout;
import java.awt.GridLayout;
import java.beans.PropertyChangeListener;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import java.util.HashMap;
import java.util.Map;
import javax.swing.DefaultComboBoxModel;
import javax.swing.JButton;
import javax.swing.JComboBox;
import javax.swing.JComponent;
import javax.swing.JPanel;
import javax.swing.ListSelectionModel;
import javax.swing.Timer;
import javax.swing.table.AbstractTableModel;
import org.jetbrains.annotations.NotNull;

final class RadFormEditor extends UserDataHolderBase implements FileEditor {
    private static final Choice[] PALETTE = loadPalette();
    private final Project project;
    private final VirtualFile file;
    private final Document document;
    private final JPanel panel = new JPanel(new BorderLayout());
    private final JPanel reviewActions = new JPanel(new FlowLayout(FlowLayout.LEADING, 0, 0));
    private final JComboBox<String> forms = new JComboBox<>();
    private final JComboBox<Choice> palette = new JComboBox<>(PALETTE);
    private final JBList<String> controls = new JBList<>();
    private final FormCanvas canvas = new FormCanvas();
    private final Properties properties = new Properties();
    private final JBTable inspector = new JBTable(properties);
    private final JBLabel status = new JBLabel();
    private final JButton review = new JButton("Review Proposal…");
    private final JButton compare = new JButton("Show Current");
    private final JButton addForm = button("New Form…", this::addForm);
    private final JButton remove = button("Remove Control", this::removeControl);
    private final Timer refresh = new Timer(300, event -> reload());
    private boolean updating;
    private boolean disposed;
    private boolean busy;
    private boolean showingProposal;
    private final Map<String, String> events = new HashMap<>();
    private int request;
    private String revision;
    private JsonObject current;
    private JsonObject visible;
    private Review pending;

    private record Review(long stamp, String before, String after, JsonObject model, String description) {}

    private record Choice(String label, String kind, String text, int width, int height) {
        @Override public String toString() { return label; }
    }

    private static Choice[] loadPalette() {
        try (var stream = java.util.Objects.requireNonNull(RadFormEditor.class.getResourceAsStream("/control-palette.json"));
             var reader = new InputStreamReader(stream, StandardCharsets.UTF_8)) {
            return RadRustCli.JSON.fromJson(reader, Choice[].class);
        } catch (IOException error) {
            throw new java.io.UncheckedIOException(error);
        }
    }

    RadFormEditor(Project project, VirtualFile file) {
        this.project = project;
        this.file = file;
        document = java.util.Objects.requireNonNull(FileDocumentManager.getInstance().getDocument(file));
        installUi();
        refresh.setRepeats(false);
        document.addDocumentListener(new DocumentListener() {
            @Override
            public void documentChanged(@NotNull DocumentEvent event) {
                request++;
                busy = false;
                revision = null;
                pending = null;
                showingProposal = false;
                controlsState();
                refresh.restart();
            }
        }, this);
        refresh.start();
    }

    private void installUi() {
        var toolbar = new JPanel(new FlowLayout(FlowLayout.LEADING, JBUI.scale(6), JBUI.scale(4)));
        forms.getAccessibleContext().setAccessibleName("Forms");
        forms.addActionListener(event -> {
            if (!updating) {
                showControls(null);
            }
        });
        toolbar.add(forms);
        toolbar.add(addForm);
        palette.getAccessibleContext().setAccessibleName("Component palette");
        palette.setToolTipText("Choose a component and click the form to place it");
        toolbar.add(palette);
        toolbar.add(remove);
        review.addActionListener(event -> chooseProposal());
        toolbar.add(review);
        compare.addActionListener(event -> {
            showingProposal = !showingProposal;
            display(showingProposal ? pending.model() : current);
            controlsState();
        });
        reviewActions.add(compare);
        reviewActions.add(button("Show Diff", this::showDiff));
        reviewActions.add(button("Apply Proposal", this::applyProposal));
        reviewActions.add(button("Discard", this::discardProposal));
        toolbar.add(reviewActions);
        panel.add(toolbar, BorderLayout.NORTH);

        controls.setSelectionMode(ListSelectionModel.SINGLE_SELECTION);
        controls.getAccessibleContext().setAccessibleName("Controls");
        controls.addListSelectionListener(event -> {
            if (!updating && !event.getValueIsAdjusting()) {
                showSelection();
            }
        });
        inspector.getAccessibleContext().setAccessibleName("Control properties");
        inspector.putClientProperty("terminateEditOnFocusLost", Boolean.TRUE);
        var sidebar = new JPanel(new GridLayout(2, 1));
        sidebar.add(new JBScrollPane(controls));
        sidebar.add(new JBScrollPane(inspector));
        var split = new JBSplitter(false, 0.72f);
        split.setFirstComponent(new JBScrollPane(canvas));
        split.setSecondComponent(sidebar);
        panel.add(split, BorderLayout.CENTER);

        status.setBorder(JBUI.Borders.empty(4, 8));
        panel.add(status, BorderLayout.SOUTH);
        setStatus(null);
        controlsState();
    }

    private static JButton button(String name, Runnable action) {
        var button = new JButton(name);
        button.addActionListener(event -> action.run());
        return button;
    }

    private void reload() {
        startEvaluation(() -> null, (stamp, source, result) -> {
            events.clear();
            for (var entry : result.getAsJsonArray("control_events")) {
                var event = entry.getAsJsonObject();
                events.put(event.get("kind").getAsString(), event.get("event").getAsString());
            }
            revision = result.get("revision").getAsString();
            current = result.getAsJsonObject("project");
            display(current);
            setStatus(null);
        });
    }

    private void chooseProposal() {
        var descriptor = FileChooserDescriptorFactory.singleFile()
            .withTitle("Open RadRust Proposal");
        FileChooser.chooseFile(descriptor, project, panel, null, proposal -> startEvaluation(() -> {
            try (var stream = proposal.getInputStream()) {
                byte[] contents = stream.readNBytes(32 * 1024 * 1024 + 1);
                if (contents.length > 32 * 1024 * 1024) {
                    throw new IOException("The proposal exceeds the 32 MiB input limit.");
                }
                return new String(contents, StandardCharsets.UTF_8);
            }
        }, (stamp, source, result) -> {
            JsonObject model = result.getAsJsonObject("after");
            pending = new Review(stamp, source, formatted(model), model, result.get("description").getAsString());
            showingProposal = true;
            display(model);
            setStatus("Proposed changes · " + pending.description());
        }));
    }

    private void showDiff() {
        if (pending == null) {
            return;
        }
        var factory = DiffContentFactory.getInstance();
        DiffManager.getInstance().showDiff(project, new SimpleDiffRequest(
            "RadRust Proposal", factory.create(project, pending.before(), file.getFileType()),
            factory.create(project, pending.after(), file.getFileType()), "Current", "Proposed"
        ));
    }

    private void applyProposal() {
        if (pending != null && replaceDocument(pending.stamp(), pending.after(), "Apply RadRust Proposal")) {
            setStatus("Proposal applied. Use Undo to revert.");
        }
    }

    private void discardProposal() {
        pending = null;
        showingProposal = false;
        display(current);
        controlsState();
        setStatus(null);
    }

    private boolean replaceDocument(long stamp, String source, String command) {
        if (document.getModificationStamp() != stamp) {
            setStatus("The form changed. Review the edit again.");
            return false;
        }
        if (!document.isWritable()) {
            setStatus("The form is read-only.");
            return false;
        }
        WriteCommandAction.writeCommandAction(project).withName(command).run(() -> document.setText(source));
        return true;
    }

    private void addForm() {
        if (!canEdit()) {
            return;
        }
        String title = Messages.showInputDialog(project, "Form title", "New Form", null);
        if (title == null || title.isBlank() || !canEdit()) {
            return;
        }
        var form = new JsonObject();
        form.addProperty("id", nextId("form", current.getAsJsonArray("forms")));
        form.addProperty("title", title.strip());
        form.addProperty("width", 250);
        form.addProperty("height", 150);
        form.add("controls", new JsonArray());
        var action = new JsonObject();
        action.addProperty("action", "add_form");
        action.add("form", form);
        makeEdit(action, "Add RadRust Form", form.get("id").getAsString(), null);
    }

    private void placeControl(int x, int y) {
        Choice choice = (Choice) palette.getSelectedItem();
        if (choice == null || choice.kind() == null) {
            controls.clearSelection();
            return;
        }
        if (!canEdit()) {
            return;
        }
        JsonObject form = selectedForm();
        int formWidth = form.get("width").getAsInt();
        int formHeight = form.get("height").getAsInt();
        int width = Math.min(choice.width(), formWidth);
        int height = Math.min(choice.height(), formHeight);
        var bounds = new JsonObject();
        bounds.addProperty("x", Math.clamp(x, 0, formWidth - width));
        bounds.addProperty("y", Math.clamp(y, 0, formHeight - height));
        bounds.addProperty("width", width);
        bounds.addProperty("height", height);
        var control = new JsonObject();
        control.addProperty("id", nextId(choice.kind(), form.getAsJsonArray("controls")));
        control.addProperty("kind", choice.kind());
        control.addProperty("text", choice.text());
        control.add("bounds", bounds);
        palette.setSelectedIndex(0);
        var action = controlAction("add_control");
        action.add("control", control);
        makeEdit(action, "Place RadRust Control", form.get("id").getAsString(), control.get("id").getAsString());
    }

    private static String nextId(String prefix, JsonArray items) {
        var ids = new java.util.HashSet<String>();
        items.forEach(item -> ids.add(item.getAsJsonObject().get("id").getAsString()));
        for (int index = 1; ; index++) {
            String id = prefix + "_" + index;
            if (!ids.contains(id)) {
                return id;
            }
        }
    }

    private void moveControl(int index, int x, int y) {
        if (!canEdit()) {
            drawForm();
            return;
        }
        JsonObject updated = selectedForm().getAsJsonArray("controls").get(index).getAsJsonObject().deepCopy();
        var bounds = updated.getAsJsonObject("bounds");
        if (bounds.get("x").getAsInt() == x && bounds.get("y").getAsInt() == y) {
            drawForm();
            return;
        }
        bounds.addProperty("x", x);
        bounds.addProperty("y", y);
        setControl(updated, "Move RadRust Control");
    }

    private void removeControl() {
        JsonObject selected = selectedControl();
        if (canEdit() && selected != null) {
            var action = controlAction("remove_control");
            action.addProperty("control_id", selected.get("id").getAsString());
            makeEdit(action, "Remove RadRust Control");
        }
    }

    private void editProperty(String name, String value) {
        var control = selectedControl();
        if (!canEdit() || control == null) {
            return;
        }
        JsonObject updated = control.deepCopy();
        try {
            switch (name) {
                case "Text" -> updated.addProperty("text", value);
                case "Handler" -> {
                    if (value.isBlank()) {
                        updated.remove("handler");
                    } else {
                        updated.addProperty("handler", value);
                    }
                }
                default -> updated.getAsJsonObject("bounds").addProperty(
                    name.toLowerCase(java.util.Locale.ROOT), Integer.parseInt(value.strip())
                );
            }
        } catch (NumberFormatException error) {
            setStatus(name + " must be a whole number in dialog units.");
            return;
        }
        if (updated.equals(control)) {
            return;
        }
        setControl(updated, "Edit RadRust Control");
    }

    private void setControl(JsonObject updated, String command) {
        var action = controlAction("set_control");
        action.add("control", updated);
        makeEdit(action, command);
    }

    private JsonObject controlAction(String kind) {
        var action = new JsonObject();
        action.addProperty("action", kind);
        action.addProperty("form_id", selectedForm().get("id").getAsString());
        return action;
    }

    private void makeEdit(JsonObject action, String command) {
        JsonObject form = selectedForm();
        JsonObject control = selectedControl();
        makeEdit(action, command, form.get("id").getAsString(),
            control == null ? null : control.get("id").getAsString());
    }

    private void makeEdit(JsonObject action, String command, String formId, String controlId) {
        if (!canEdit()) {
            return;
        }
        var actions = new JsonArray();
        actions.add(action);
        var proposal = new JsonObject();
        proposal.addProperty("version", 1);
        proposal.addProperty("base_revision", revision);
        proposal.addProperty("description", command);
        proposal.add("actions", actions);
        startEvaluation(() -> proposal.toString(), (stamp, source, result) -> {
            var updated = result.getAsJsonObject("after");
            if (replaceDocument(stamp, formatted(updated), command)) {
                refresh.stop();
                revision = result.get("revision").getAsString();
                current = updated;
                display(current, formId, controlId);
                setStatus(null);
            }
        });
    }

    private static String formatted(JsonObject model) {
        return RadRustCli.JSON.toJson(model) + "\n";
    }

    private void startEvaluation(ProposalSource proposal, ResultHandler handler) {
        int ticket = ++request;
        long stamp = document.getModificationStamp();
        String source = document.getText();
        busy = true;
        controlsState();
        setStatus("Checking form…");
        var application = ApplicationManager.getApplication();
        application.executeOnPooledThread(() -> {
            try {
                JsonObject result = RadRustCli.evaluate(source, proposal.read());
                application.invokeLater(() -> {
                    if (complete(ticket, stamp)) {
                        handler.accept(stamp, source, result);
                        controlsState();
                    }
                });
            } catch (Exception error) {
                application.invokeLater(() -> {
                    if (complete(ticket, stamp)) {
                        if (revision == null) {
                            display(null);
                        } else {
                            drawForm();
                        }
                        setStatus(error.getMessage() == null ? "Could not read the form." : error.getMessage());
                    }
                });
            }
        });
    }

    private interface ProposalSource {
        String read() throws IOException;
    }

    private interface ResultHandler {
        void accept(long stamp, String source, JsonObject result);
    }

    private boolean complete(int ticket, long stamp) {
        if (disposed || project.isDisposed() || request != ticket || document.getModificationStamp() != stamp) {
            return false;
        }
        busy = false;
        controlsState();
        return true;
    }

    private void display(JsonObject model) {
        JsonObject oldForm = selectedForm();
        String formId = oldForm == null ? null : oldForm.get("id").getAsString();
        String controlId = selectedControl() == null ? null : selectedControl().get("id").getAsString();
        display(model, formId, controlId);
    }

    private void display(JsonObject model, String formId, String controlId) {
        visible = model;
        updating = true;
        try {
            var entries = new DefaultComboBoxModel<String>();
            int selected = 0;
            if (model != null) {
                for (var entry : model.getAsJsonArray("forms")) {
                    JsonObject form = entry.getAsJsonObject();
                    if (form.get("id").getAsString().equals(formId)) {
                        selected = entries.getSize();
                    }
                    entries.addElement(form.get("title").getAsString());
                }
            }
            forms.setModel(entries);
            if (entries.getSize() > 0) {
                forms.setSelectedIndex(selected);
            }
        } finally {
            updating = false;
        }
        showControls(controlId);
    }

    private void showControls(String controlId) {
        JsonObject form = selectedForm();
        updating = true;
        try {
            var names = new java.util.ArrayList<String>();
            int selected = -1;
            if (form != null) {
                for (var entry : form.getAsJsonArray("controls")) {
                    JsonObject control = entry.getAsJsonObject();
                    String id = control.get("id").getAsString();
                    if (id.equals(controlId)) {
                        selected = names.size();
                    }
                    names.add(id);
                }
            }
            controls.setListData(names.toArray(String[]::new));
            controls.setSelectedIndex(selected);
        } finally {
            updating = false;
        }
        drawForm();
        showSelection();
    }

    private JsonObject selectedForm() {
        int index = forms.getSelectedIndex();
        return visible == null || index < 0 ? null : visible.getAsJsonArray("forms").get(index).getAsJsonObject();
    }

    private JsonObject selectedControl() {
        JsonObject form = selectedForm();
        int index = controls.getSelectedIndex();
        return form == null || index < 0 ? null : form.getAsJsonArray("controls").get(index).getAsJsonObject();
    }

    private void showSelection() {
        if (inspector.isEditing()) {
            inspector.getCellEditor().cancelCellEditing();
        }
        properties.fireTableDataChanged();
        canvas.select(controls.getSelectedIndex());
        controlsState();
    }

    private void drawForm() {
        canvas.showForm(selectedForm(), new FormCanvas.Interaction() {
            @Override public void select(int index, int x, int y) {
                if (palette.getSelectedIndex() > 0) {
                    placeControl(x, y);
                } else {
                    controls.setSelectedIndex(index);
                }
            }
            @Override public void place(int x, int y) { placeControl(x, y); }
            @Override public boolean canMove() { return canEdit() && palette.getSelectedIndex() == 0; }
            @Override public void move(int index, int x, int y) { moveControl(index, x, y); }
        });
        canvas.select(controls.getSelectedIndex());
    }

    private boolean canEdit() {
        return revision != null && !busy && pending == null && document.isWritable();
    }

    private void controlsState() {
        forms.setVisible(visible != null);
        addForm.setEnabled(canEdit());
        palette.setEnabled(canEdit());
        remove.setEnabled(canEdit() && selectedControl() != null);
        review.setEnabled(revision != null && !busy && pending == null);
        reviewActions.setVisible(pending != null);
        compare.setText(showingProposal ? "Show Current" : "Show Proposed");
    }

    private void setStatus(String message) {
        status.setText(message);
        status.setVisible(message != null);
    }

    @Override public @NotNull JComponent getComponent() { return panel; }
    @Override public JComponent getPreferredFocusedComponent() { return controls; }
    @Override public @NotNull String getName() { return "Design"; }
    @Override public @NotNull VirtualFile getFile() { return file; }
    @Override public void setState(@NotNull FileEditorState state) {}
    @Override public boolean isModified() { return FileDocumentManager.getInstance().isDocumentUnsaved(document); }
    @Override public boolean isValid() { return file.isValid(); }
    @Override public void addPropertyChangeListener(@NotNull PropertyChangeListener listener) {}
    @Override public void removePropertyChangeListener(@NotNull PropertyChangeListener listener) {}
    @Override public void dispose() {
        disposed = true;
        refresh.stop();
    }

    private final class Properties extends AbstractTableModel {
        private final String[] names = {"ID", "Kind", "Text", "X", "Y", "Width", "Height", "Event", "Handler"};

        @Override public int getRowCount() {
            JsonObject control = selectedControl();
            if (control == null) {
                return 0;
            }
            return events.containsKey(control.get("kind").getAsString()) ? names.length : names.length - 2;
        }
        @Override public int getColumnCount() { return 2; }
        @Override public String getColumnName(int column) { return column == 0 ? "Property" : "Value"; }
        @Override public boolean isCellEditable(int row, int column) { return column == 1 && row > 1 && row != 7 && canEdit(); }

        @Override
        public Object getValueAt(int row, int column) {
            if (column == 0) {
                return names[row];
            }
            JsonObject control = selectedControl();
            if (row == 7) {
                return events.get(control.get("kind").getAsString());
            }
            String key = names[row].toLowerCase(java.util.Locale.ROOT);
            JsonObject object = row >= 3 && row <= 6 ? control.getAsJsonObject("bounds") : control;
            return object.has(key) ? object.get(key).getAsString() : "";
        }

        @Override
        public void setValueAt(Object value, int row, int column) {
            editProperty(names[row], String.valueOf(value));
        }
    }
}
