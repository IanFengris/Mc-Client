package io.github.ianfengris.mcclient.gui;

import io.github.ianfengris.mcclient.gui.theme.Theme;
import io.github.ianfengris.mcclient.gui.widget.Canvas;
import io.github.ianfengris.mcclient.gui.widget.StyledButton;
import io.github.ianfengris.mcclient.gui.widget.StyledSlider;
import io.github.ianfengris.mcclient.gui.widget.ToggleSwitch;
import io.github.ianfengris.mcclient.module.Module;
import io.github.ianfengris.mcclient.setting.BoolSetting;
import io.github.ianfengris.mcclient.setting.KeySetting;
import io.github.ianfengris.mcclient.setting.NumberSetting;
import io.github.ianfengris.mcclient.setting.Setting;
import java.util.ArrayList;
import java.util.List;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.CommonComponents;
import net.minecraft.network.chat.Component;

/** The settings of one module as rows: label on the left, widget on the right. */
final class ModuleSettingsScreen extends ModScreen {
    private static final int ROW = 20;
    /** More settings than this are split into two columns, so they fit on small windows. */
    private static final int ROWS_PER_COLUMN = 7;
    private static final int NARROW_PANEL = 280;
    private static final int WIDE_PANEL = 440;
    private static final int COLUMN_GAP = 12;
    private static final int MAX_CONTROL_WIDTH = 100;
    private static final int BUTTON_WIDTH = 80;

    private final Module module;
    private final List<Label> labels = new ArrayList<>();

    private record Label(String text, int x, int y) {
    }

    ModuleSettingsScreen(Module module, Screen parent) {
        super(module.name(), parent);
        this.module = module;
    }

    @Override
    protected void init() {
        int columns = module.settings.size() > ROWS_PER_COLUMN ? 2 : 1;
        int rows = (module.settings.size() + columns - 1) / columns;
        layoutPanel(columns == 1 ? NARROW_PANEL : WIDE_PANEL, rows * ROW);
        int columnWidth = (panelWidth - 2 * PADDING - (columns - 1) * COLUMN_GAP) / columns;
        labels.clear();
        for (int i = 0; i < module.settings.size(); i++) {
            int x = panelX + PADDING + i % columns * (columnWidth + COLUMN_GAP);
            // Two columns leave less room, so the labels get a bit more of it.
            int controlWidth = Math.min(MAX_CONTROL_WIDTH, columns == 1 ? columnWidth / 2 : columnWidth * 9 / 20);
            addRow(module.settings.get(i), x, panelY + HEADER + i / columns * ROW, columnWidth, controlWidth);
        }
        addFooter();
    }

    private void addRow(Setting setting, int x, int y, int columnWidth, int controlWidth) {
        Component name = setting.name(module.id);
        int right = x + columnWidth;
        int used = setting instanceof BoolSetting ? ToggleSwitch.WIDTH : controlWidth;
        labels.add(new Label(Canvas.fit(name, columnWidth - used - 4), x, y + 6));
        if (setting instanceof BoolSetting toggle) {
            addRenderableWidget(new ToggleSwitch(right - ToggleSwitch.WIDTH, y + 4, name, toggle.value,
                    on -> toggle.value = on));
        } else if (setting instanceof NumberSetting number) {
            addRenderableWidget(new StyledSlider(right - controlWidth, y + 4, controlWidth, name, number));
        } else if (setting instanceof KeySetting key) {
            addRenderableWidget(keyField(right - controlWidth, y + 3, controlWidth, name, key));
        }
    }

    private void addFooter() {
        if (module.hasResetButton()) {
            addRenderableWidget(new StyledButton(panelX + PADDING, footerY(), BUTTON_WIDTH,
                    Component.translatable("mcclient.settings.reset"), false, this::reset));
        }
        addRenderableWidget(new StyledButton(panelX + panelWidth - PADDING - BUTTON_WIDTH, footerY(), BUTTON_WIDTH,
                CommonComponents.GUI_DONE, true, this::onClose));
    }

    private void reset() {
        for (Setting setting : module.settings) {
            if (setting instanceof NumberSetting number) {
                number.reset();
            }
        }
        rebuildWidgets();
    }

    @Override
    void drawContent(Canvas canvas, Theme theme, int mouseX, int mouseY) {
        super.drawContent(canvas, theme, mouseX, mouseY);
        for (int i = 0; i < labels.size(); i++) {
            Label label = labels.get(i);
            canvas.text(label.text(), label.x(), label.y(), theme.text());
        }
    }
}
