package org.radrust.designer;

import com.intellij.openapi.fileEditor.FileEditor;
import com.intellij.openapi.fileEditor.FileEditorPolicy;
import com.intellij.openapi.fileEditor.FileEditorProvider;
import com.intellij.openapi.project.DumbAware;
import com.intellij.openapi.project.Project;
import com.intellij.openapi.vfs.VirtualFile;

public final class RadFormEditorProvider implements FileEditorProvider, DumbAware {
    static final String ID = "radrust-form-designer";
    @Override
    public boolean accept(Project project, VirtualFile file) {
        return file.isInLocalFileSystem() && !file.isDirectory() && file.getName().endsWith(".radform.json");
    }

    @Override
    public FileEditor createEditor(Project project, VirtualFile file) {
        return new RadFormEditor(project, file);
    }

    @Override
    public String getEditorTypeId() {
        return ID;
    }

    @Override
    public FileEditorPolicy getPolicy() {
        return FileEditorPolicy.PLACE_AFTER_DEFAULT_EDITOR;
    }
}
