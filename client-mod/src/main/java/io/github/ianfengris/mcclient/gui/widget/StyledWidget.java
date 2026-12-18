package io.github.ianfengris.mcclient.gui.widget;

import com.mojang.blaze3d.platform.InputConstants;
import io.github.ianfengris.mcclient.gui.theme.Theme;
import net.minecraft.client.Minecraft;
//? if >=26.1 {
import net.minecraft.client.gui.GuiGraphicsExtractor;
//?} else {
/*import net.minecraft.client.gui.GuiGraphics;
*///?}
import net.minecraft.client.gui.components.AbstractWidget;
import net.minecraft.client.gui.narration.NarrationElementOutput;
//? if >=1.21.9 {
import net.minecraft.client.input.KeyEvent;
import net.minecraft.client.input.MouseButtonEvent;
//?}
import net.minecraft.network.chat.Component;

/**
 * Base of the mod's widgets: turns the drawing and input methods of each version into {@link #draw},
 * {@link #pressAt}, {@link #dragTo} and {@link #key}. Focus, Tab order and narration come from the game.
 */
public abstract class StyledWidget extends AbstractWidget {
    private final Ease hover = new Ease(false);

    StyledWidget(int x, int y, int width, int height, Component message) {
        super(x, y, width, height, message);
    }

    /** @param highlight 0 to 1, how far the hover or focus highlight has faded in */
    abstract void draw(Canvas canvas, Theme theme, float highlight);

    /** A left click at this x position. */
    void pressAt(double mouseX) {
    }

    /** The mouse moved to this x position with the button held. */
    void dragTo(double mouseX) {
    }

    /** @return true when the focused widget used the key */
    boolean key(int key) {
        return false;
    }

    static boolean isActivationKey(int key) {
        return key == InputConstants.KEY_RETURN || key == InputConstants.KEY_NUMPADENTER
                || key == InputConstants.KEY_SPACE;
    }

    void playClick() {
        playDownSound(Minecraft.getInstance().getSoundManager());
    }

    /** The ring that shows which widget the keyboard is on. */
    void drawFocus(Canvas canvas, Theme theme) {
        if (isFocused() && active) {
            canvas.outline(getX() - 1, getY() - 1, width + 2, height + 2, theme.hi());
        }
    }

    private void drawAll(Canvas canvas) {
        draw(canvas, Theme.current(), hover.update(active && (isHovered() || isFocused())));
    }

    //? if >=26.4 {
    @Override
    protected void extractWidgetRenderState(GuiGraphicsExtractor graphics) {
        drawAll(Canvas.of(graphics));
    }
    //?} else if >=26.1 {
    /*@Override
    protected void extractWidgetRenderState(GuiGraphicsExtractor graphics, int mouseX, int mouseY, float delta) {
        drawAll(Canvas.of(graphics));
    }
    *///?} else {
    /*@Override
    protected void renderWidget(GuiGraphics graphics, int mouseX, int mouseY, float delta) {
        drawAll(Canvas.of(graphics));
    }
    *///?}

    //? if >=1.21.9 {
    @Override
    public void onClick(MouseButtonEvent event, boolean doubleClick) {
        pressAt(event.x());
    }

    @Override
    protected void onDrag(MouseButtonEvent event, double dragX, double dragY) {
        dragTo(event.x());
    }

    @Override
    public boolean keyPressed(KeyEvent event) {
        return active && key(event.key());
    }
    //?} else {
    /*@Override
    public void onClick(double mouseX, double mouseY) {
        pressAt(mouseX);
    }

    @Override
    protected void onDrag(double mouseX, double mouseY, double dragX, double dragY) {
        dragTo(mouseX);
    }

    @Override
    public boolean keyPressed(int key, int scanCode, int modifiers) {
        return active && key(key);
    }
    *///?}

    @Override
    protected void updateWidgetNarration(NarrationElementOutput output) {
        defaultButtonNarrationText(output);
    }
}
