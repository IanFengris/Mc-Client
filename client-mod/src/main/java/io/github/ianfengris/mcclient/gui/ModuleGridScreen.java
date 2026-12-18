package io.github.ianfengris.mcclient.gui;

import io.github.ianfengris.mcclient.Platform;
import io.github.ianfengris.mcclient.gui.theme.Theme;
import io.github.ianfengris.mcclient.gui.widget.Canvas;
import io.github.ianfengris.mcclient.gui.widget.ModuleCard;
import io.github.ianfengris.mcclient.gui.widget.StyledButton;
import io.github.ianfengris.mcclient.gui.widget.ToggleSwitch;
import io.github.ianfengris.mcclient.module.Module;
import io.github.ianfengris.mcclient.module.Modules;
import java.util.ArrayList;
import java.util.List;
import net.minecraft.client.gui.components.Tooltip;
import net.minecraft.network.chat.CommonComponents;
import net.minecraft.network.chat.Component;

/** The Right-Shift menu: one card per module with its switch and settings button. */
public final class ModuleGridScreen extends ModScreen {
    // shortcut: no scrolling; two columns fit 8 modules on the smallest window, add scrolling after that.
    private static final int COLUMNS = 2;
    private static final int PANEL_WIDTH = 400;
    private static final int GAP = 4;
    private static final int GEAR_SIZE = 14;
    private static final int CONTROLS_WIDTH = ToggleSwitch.WIDTH + GAP + GEAR_SIZE;
    private static final int KEY_WIDTH = 90;
    private static final int DONE_WIDTH = 80;
    private static final Component KEY_LABEL = Component.translatable("mcclient.menu.key");

    private final List<ModuleCard> cards = new ArrayList<>();

    public ModuleGridScreen() {
        super(Component.translatable("mcclient.menu.title"), null);
    }

    @Override
    protected void init() {
        int rows = (Modules.ALL.size() + COLUMNS - 1) / COLUMNS;
        layoutPanel(PANEL_WIDTH, rows * (ModuleCard.HEIGHT + GAP));
        int cardWidth = (panelWidth - 2 * PADDING - (COLUMNS - 1) * GAP) / COLUMNS;
        cards.clear();
        for (int i = 0; i < Modules.ALL.size(); i++) {
            int x = panelX + PADDING + i % COLUMNS * (cardWidth + GAP);
            int y = panelY + HEADER + i / COLUMNS * (ModuleCard.HEIGHT + GAP);
            addCard(Modules.ALL.get(i), x, y, cardWidth);
        }
        int keyX = panelX + PADDING + font.width(KEY_LABEL) + PADDING;
        addRenderableWidget(keyField(keyX, footerY() + 3, KEY_WIDTH, KEY_LABEL, MenuKey.SETTING));
        addRenderableWidget(new StyledButton(panelX + panelWidth - PADDING - DONE_WIDTH, footerY(), DONE_WIDTH,
                CommonComponents.GUI_DONE, true, this::onClose));
    }

    private void addCard(Module module, int x, int y, int cardWidth) {
        ModuleCard card = new ModuleCard(module, x, y, cardWidth, CONTROLS_WIDTH);
        cards.add(card);
        int right = x + cardWidth - 6;
        if (!module.settings.isEmpty()) {
            Component description = Component.translatable("mcclient.menu.settings", module.name());
            addRenderableWidget(StyledButton.icon(right - CONTROLS_WIDTH, y + 5, GEAR_SIZE, "⚙", description,
                    () -> Platform.setScreen(new ModuleSettingsScreen(module, this))));
        }
        ToggleSwitch toggle = addRenderableWidget(new ToggleSwitch(right - ToggleSwitch.WIDTH, y + 6, module.name(),
                module.enabled, on -> module.enabled = on));
        if (card.isCut()) {
            toggle.setTooltip(Tooltip.create(module.description()));
        }
    }

    @Override
    void drawContent(Canvas canvas, Theme theme, int mouseX, int mouseY) {
        super.drawContent(canvas, theme, mouseX, mouseY);
        for (int i = 0; i < cards.size(); i++) {
            cards.get(i).draw(canvas, theme, mouseX, mouseY);
        }
        canvas.text(KEY_LABEL, panelX + PADDING, footerY() + 6, theme.muted());
    }

    @Override
    boolean handleKey(int key) {
        if (super.handleKey(key)) {
            return true;
        }
        if (key != MenuKey.SETTING.key) {
            return false;
        }
        MenuKey.consume();
        onClose();
        return true;
    }
}
