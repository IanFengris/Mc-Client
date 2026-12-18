package io.github.ianfengris.mcclient.gui.widget;

import com.mojang.blaze3d.platform.InputConstants;
import io.github.ianfengris.mcclient.gui.theme.Theme;
import io.github.ianfengris.mcclient.setting.NumberSetting;
import net.minecraft.client.gui.narration.NarratedElementType;
import net.minecraft.client.gui.narration.NarrationElementOutput;
import net.minecraft.network.chat.Component;

/** A number setting as a track with a knob and the value beside it. Arrow keys move it one step. */
public final class StyledSlider extends StyledWidget {
    private static final int VALUE_WIDTH = 28;
    private static final int TRACK_HEIGHT = 4;
    private static final int KNOB_WIDTH = 6;
    private static final int KNOB_HEIGHT = 12;
    private final Component name;
    private final NumberSetting setting;
    private String valueText;

    /** @param name read out by the narrator together with the value */
    public StyledSlider(int x, int y, int width, Component name, NumberSetting setting) {
        super(x, y, width, KNOB_HEIGHT, name);
        this.name = name;
        this.setting = setting;
        updateText();
    }

    @Override
    void draw(Canvas canvas, Theme theme, float highlight) {
        int trackY = getY() + (height - TRACK_HEIGHT) / 2;
        double fraction = (setting.value - setting.min) / (setting.max - setting.min);
        int knobX = getX() + (int) Math.round(fraction * (trackWidth() - KNOB_WIDTH));
        canvas.rounded(getX(), trackY, trackWidth(), TRACK_HEIGHT,
                Theme.mix(theme.background(), theme.muted(), 0.25f));
        canvas.rounded(getX(), trackY, knobX - getX() + KNOB_WIDTH / 2, TRACK_HEIGHT, theme.accent());
        canvas.rounded(knobX, getY(), KNOB_WIDTH, KNOB_HEIGHT, Theme.mix(theme.text(), theme.hi(), highlight));
        drawFocus(canvas, theme);
        canvas.text(valueText, getX() + width - Canvas.font().width(valueText), getY() + 2, theme.text());
    }

    @Override
    void pressAt(double mouseX) {
        // The value text is not part of the track; a click there must not jump to the maximum.
        if (mouseX < getX() + trackWidth()) {
            dragTo(mouseX);
        }
    }

    @Override
    void dragTo(double mouseX) {
        double fraction = (mouseX - getX() - KNOB_WIDTH / 2.0) / (trackWidth() - KNOB_WIDTH);
        setting.set(setting.min + fraction * (setting.max - setting.min));
        updateText();
    }

    @Override
    boolean key(int key) {
        if (key != InputConstants.KEY_LEFT && key != InputConstants.KEY_RIGHT) {
            return false;
        }
        setting.set(setting.value + (key == InputConstants.KEY_LEFT ? -setting.step : setting.step));
        updateText();
        return true;
    }

    @Override
    protected void updateWidgetNarration(NarrationElementOutput output) {
        output.add(NarratedElementType.TITLE, Component.translatable("gui.narrate.slider", getMessage()));
        if (active) {
            output.add(NarratedElementType.USAGE, Component.translatable("narration.slider.usage.focused"));
        }
    }

    private int trackWidth() {
        return width - VALUE_WIDTH;
    }

    private void updateText() {
        valueText = setting.text();
        setMessage(name.copy().append(": " + valueText));
    }
}
