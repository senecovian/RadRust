package org.radrust.designer;

import com.intellij.facet.ui.ValidationResult;
import com.intellij.icons.AllIcons;
import com.intellij.ide.util.projectWizard.SettingsStep;
import com.intellij.openapi.application.ApplicationManager;
import com.intellij.openapi.fileEditor.FileEditorManager;
import com.intellij.openapi.module.Module;
import com.intellij.openapi.progress.ProgressManager;
import com.intellij.openapi.project.Project;
import com.intellij.openapi.startup.StartupManager;
import com.intellij.openapi.ui.Messages;
import com.intellij.openapi.ui.ValidationInfo;
import com.intellij.openapi.vfs.LocalFileSystem;
import com.intellij.openapi.vfs.VirtualFile;
import com.intellij.platform.DirectoryProjectGeneratorBase;
import com.intellij.platform.ProjectGeneratorPeer;
import com.intellij.ui.components.JBLabel;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.InvalidPathException;
import java.nio.file.Path;
import javax.swing.Icon;
import javax.swing.JComponent;

public final class FormApplicationGenerator extends DirectoryProjectGeneratorBase<Boolean> {
    @Override public String getName() { return "Form Application"; }
    @Override public Icon getLogo() { return AllIcons.FileTypes.UiForm; }

    @Override
    public String getDescription() {
        return "Create a Rust Cargo project with a RadRust form and open the visual designer.";
    }

    @Override
    public ProjectGeneratorPeer<Boolean> createPeer() {
        return new ProjectGeneratorPeer<>() {
            @Override
            public void buildUI(SettingsStep step) {
                step.addSettingsComponent(getComponent());
            }

            @Override public JComponent getComponent() { return new JBLabel(getDescription()); }
            @Override public Boolean getSettings() { return true; }
            @Override public ValidationInfo validate() { return null; }
            @Override public boolean isBackgroundJobRunning() { return false; }
        };
    }

    @Override
    public ValidationResult validate(String location) {
        try {
            RadRustCli.executable();
            Path directory = Path.of(location);
            for (String file : new String[]{"Cargo.toml", "main.radform.json", "src/main.rs"}) {
                if (Files.exists(directory.resolve(file))) {
                    return new ValidationResult("Choose a location without an existing " + file + ".");
                }
            }
            return ValidationResult.OK;
        } catch (IOException | InvalidPathException error) {
            return new ValidationResult(error.getMessage());
        }
    }

    @Override
    public void generateProject(Project project, VirtualFile baseDir, Boolean settings, Module module) {
        try {
            Path form = ProgressManager.getInstance().runProcessWithProgressSynchronously(
                () -> RadRustCli.scaffold(baseDir.toNioPath(), project.getName()),
                "Creating Form Application", false, project
            );
            StartupManager.getInstance(project).runAfterOpened(() -> {
                VirtualFile file = LocalFileSystem.getInstance().refreshAndFindFileByNioFile(form);
                if (file != null) {
                    var manager = FileEditorManager.getInstance(project);
                    manager.requestOpenFile(file).thenAccept(editor -> ApplicationManager.getApplication().invokeLater(() -> {
                        if (!project.isDisposed()) {
                            manager.setSelectedEditor(file, RadFormEditorProvider.ID);
                        }
                    }));
                }
            });
        } catch (Exception error) {
            Messages.showErrorDialog(project, error.getMessage(), "Could Not Create Form Application");
        }
    }
}
