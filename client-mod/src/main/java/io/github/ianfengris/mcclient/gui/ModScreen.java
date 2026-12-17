package io.github.ianfengris.mcclient.gui;

import com.mojang.blaze3d.platform.InputConstants;
import io.github.ianfengris.mcclient.Platform;
import io.github.ianfengris.mcclient.config.Config;
import io.github.ianfengris.mcclient.gui.theme.Theme;
import io.github.ianfengris.mcclient.gui.widget.Canvas;
import io.github.ianfengris.mcclient.gui.widget.Heading;
import io.github.ianfengris.mcclient.gui.widget.KeyField;
import io.github.ianfengris.mcclient.gui.widget.Panel;
import io.github.ianfengris.mcclient.setting.KeySetting;
//? if >=26.1 {
import net.minecraft.client.gui.GuiGraphicsExtractor;
//?} else {
/*import net.minecraft.client.gui.GuiGraphics;
*///?}
import net.minecraft.client.gui.screens.Screen;
//? if >=1.21.9 {
import net.minecraft.client.input.KeyEvent;
//?}
import net.minecraft.network.chat.Component;

/** Base of the menu screens: a dimmed game, a centred panel with a title, and key capturing. */
abstract class ModScreen extends Screen {
    static final int PADDING = 8;
    static final int HEADER = 24;
    static final int FOOTER = 28;
    private static final int DIM_ALPHA = 0xA0;
    private static final int SCREEN_MARGIN = 4;

    private final Screen parent;
    /** The key field waiting for the player to press its new key, or null. */
    private KeyField capturing;
    private Heading heading;
    int panelX;
    int panelY;
    int panelWidth;
    private int panelHeight;

    ModScreen(Component title, Screen parent) {
        super(title);
        this.parent = parent;
        Theme.reload();
    }

    /** Centres the panel. Call it first in {@code init()}. */
    void layoutPanel(int wantedWidth, int contentHeight) {
        panelWidth = Math.min(wantedWidth, width - 2 * SCREEN_MARGIN);
        panelHeight = HEADER + contentHeight + FOOTER;
        panelX = (width - panelWidth) / 2;
        panelY = (height - panelHeight) / 2;
        heading = new Heading(title);
        capturing = null;
    }

    /** The y position of the buttons at the bottom of the panel. */
    int footerY() {
        return panelY + panelHeight - FOOTER + 2;
    }

    KeyField keyField(int x, int y, int fieldWidth, Component name, KeySetting setting) {
        return new KeyField(x, y, fieldWidth, name, setting, field -> {
            if (capturing != null && capturing != field) {
                capturing.assign(null);
            }
            capturing = field;
        });
    }

    /** Draws everything that is not a widget. The widgets are drawn on top of it by the game. */
    void drawContent(Canvas canvas, Theme theme, int mouseX, int mouseY) {
        canvas.fill(0, 0, width, height, Theme.alpha(theme.background(), DIM_ALPHA));
        Panel.draw(canvas, theme, panelX, panelY, panelWidth, panelHeight);
        heading.draw(canvas, width / 2, panelY + PADDING, theme.text());
    }

    // These replace the blurred or dirt background of the game.
    //? if >=26.4 {
    @Override
    public void extractBackground(GuiGraphicsExtractor graphics) {
        drawContent(Canvas.of(graphics), Theme.current(), graphics.mouseX(), graphics.mouseY());
    }
    //?} else if >=26.1 {
    /*@Override
    public void extractBackground(GuiGraphicsExtractor graphics, int mouseX, int mouseY, float delta) {
        drawContent(Canvas.of(graphics), Theme.current(), mouseX, mouseY);
    }
    *///?} else {
    /*@Override
    public void renderBackground(GuiGraphics graphics, int mouseX, int mouseY, float delta) {
        drawContent(Canvas.of(graphics), Theme.current(), mouseX, mouseY);
    }
    *///?}

    /** @return true when the key was used to set a new binding */
    boolean handleKey(int key) {
        if (capturing == null) {
            return false;
        }
        boolean cancelled = key == InputConstants.KEY_ESCAPE;
        capturing.assign(cancelled ? null : key);
        if (!cancelled) {
            MenuKey.consume();
        }
        capturing = null;
        return true;
    }

    @Override
    //? if >=1.21.9 {
    public boolean keyPressed(KeyEvent event) {
        return handleKey(event.key()) || super.keyPressed(event);
    }
    //?} else {
    /*public boolean keyPressed(int key, int scanCode, int modifiers) {
        return handleKey(key) || super.keyPressed(key, scanCode, modifiers);
    }
    *///?}

    @Override
    public void onClose() {
        Config.save();
        Platform.setScreen(parent);
    }
}
