package org.radrust.designer;

import com.google.gson.JsonObject;
import com.intellij.ui.JBColor;
import com.intellij.ui.components.JBCheckBox;
import com.intellij.ui.components.JBLabel;
import com.intellij.ui.components.JBTextField;
import com.intellij.ui.scale.JBUIScale;
import com.intellij.util.ui.JBUI;
import java.awt.Dimension;
import java.awt.Point;
import java.awt.Rectangle;
import java.awt.event.MouseAdapter;
import java.awt.event.MouseEvent;
import java.util.ArrayList;
import javax.swing.JButton;
import javax.swing.JComponent;
import javax.swing.JLayeredPane;
import javax.swing.JPanel;
import javax.swing.SwingUtilities;

final class FormCanvas extends JLayeredPane {
    interface Interaction {
        void select(int index, int x, int y);
        void place(int x, int y);
        boolean canMove();
        void move(int index, int x, int y);
    }

    private final ArrayList<JComponent> targets = new ArrayList<>();

    void showForm(JsonObject form, Interaction interaction) {
        removeAll();
        targets.clear();
        if (form == null) {
            setPreferredSize(new Dimension());
            revalidate();
            repaint();
            return;
        }

        int margin = JBUI.scale(16);
        int headerHeight = JBUI.scale(26);
        int width = pixels(form, "width");
        int height = pixels(form, "height");
        setPreferredSize(new Dimension(width + margin * 2, height + headerHeight + margin * 2));
        var title = new JBLabel(form.get("title").getAsString());
        title.setBorder(JBUI.Borders.emptyLeft(8));
        title.setBounds(margin, margin, width, headerHeight);
        add(title, DEFAULT_LAYER);

        var surface = new JPanel();
        surface.setBackground(JBColor.namedColor("TextField.background", JBColor.PanelBackground));
        surface.setBorder(JBUI.Borders.customLine(JBColor.border()));
        surface.setBounds(margin, margin + headerHeight, width, height);
        add(surface, DEFAULT_LAYER);
        surface.addMouseListener(new MouseAdapter() {
            @Override
            public void mousePressed(MouseEvent event) {
                if (SwingUtilities.isLeftMouseButton(event)) {
                    interaction.place(units(event.getX()), units(event.getY()));
                }
            }
        });

        var controls = form.getAsJsonArray("controls");
        for (int index = 0; index < controls.size(); index++) {
            addControl(controls.get(index).getAsJsonObject(), index, surface.getBounds(), interaction);
        }
        revalidate();
        repaint();
    }

    void select(int selected) {
        for (int index = 0; index < targets.size(); index++) {
            targets.get(index).setBorder(index == selected
                ? JBUI.Borders.customLine(JBColor.namedColor("List.selectionBackground", JBColor.BLUE))
                : null);
        }
    }

    private void addControl(JsonObject control, int index, Rectangle surface, Interaction interaction) {
        var bounds = control.getAsJsonObject("bounds");
        String text = control.get("text").getAsString();
        JComponent widget = switch (control.get("kind").getAsString()) {
            case "label" -> new JBLabel(text);
            case "text_input" -> new JBTextField(text);
            case "button" -> new JButton(text);
            case "checkbox" -> new JBCheckBox(text);
            default -> throw new IllegalArgumentException("Unknown RadRust control");
        };
        int x = surface.x + pixels(bounds, "x");
        int y = surface.y + pixels(bounds, "y");
        int width = pixels(bounds, "width");
        int height = pixels(bounds, "height");
        widget.setFocusable(false);
        widget.setBounds(x, y, width, height);

        var hitTarget = new JPanel();
        hitTarget.setOpaque(false);
        hitTarget.setToolTipText(control.get("id").getAsString());
        hitTarget.setBounds(x, y, width, height);
        var drag = new MouseAdapter() {
            private Point start;
            private Point origin;

            @Override
            public void mousePressed(MouseEvent event) {
                if (SwingUtilities.isLeftMouseButton(event)) {
                    Point position = SwingUtilities.convertPoint(hitTarget, event.getPoint(), FormCanvas.this);
                    interaction.select(index, units(position.x - surface.x), units(position.y - surface.y));
                    if (interaction.canMove()) {
                        start = position;
                        origin = widget.getLocation();
                    }
                }
            }

            @Override
            public void mouseDragged(MouseEvent event) {
                if (start != null) {
                    Point point = SwingUtilities.convertPoint(hitTarget, event.getPoint(), FormCanvas.this);
                    int nextX = Math.clamp(origin.x + point.x - start.x, surface.x, surface.x + surface.width - width);
                    int nextY = Math.clamp(origin.y + point.y - start.y, surface.y, surface.y + surface.height - height);
                    widget.setLocation(nextX, nextY);
                    hitTarget.setLocation(nextX, nextY);
                }
            }

            @Override
            public void mouseReleased(MouseEvent event) {
                if (start != null) {
                    start = null;
                    if (!origin.equals(widget.getLocation())) {
                        interaction.move(index, units(widget.getX() - surface.x), units(widget.getY() - surface.y));
                    }
                }
            }
        };
        hitTarget.addMouseListener(drag);
        hitTarget.addMouseMotionListener(drag);
        targets.add(hitTarget);
        add(widget, Integer.valueOf(1 + index * 2));
        add(hitTarget, Integer.valueOf(2 + index * 2));
    }

    private static int pixels(JsonObject object, String property) {
        return JBUI.scale(2 * object.get(property).getAsInt());
    }

    private static int units(int pixels) {
        return Math.round(pixels / (2 * JBUIScale.scale(1.0f)));
    }
}
