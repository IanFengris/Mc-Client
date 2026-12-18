package io.github.ianfengris.mcclient.gui.widget;

import io.github.ianfengris.mcclient.gui.theme.Theme;
import io.github.ianfengris.mcclient.module.Module;

/**
 * The background of one module in the grid: name and a one-line description. It is only drawn; the screen
 * places the toggle and the settings button on top of it.
 */
public final class ModuleCard {
    public static final int HEIGHT = 38;
    private static final int PADDING = 6;
    private final int x;
    private final int y;
    private final int width;
    private final String name;
    private final String description;
    private final Ease hover = new Ease(false);

    /** @param controlsWidth space to keep free on the right for the widgets */
    public ModuleCard(Module module, int x, int y, int width, int controlsWidth) {
        this.x = x;
        this.y = y;
        this.width = width;
        this.name = Canvas.fit(module.name(), width - controlsWidth - 2 * PADDING);
        this.description = Canvas.fit(module.description(), width - 2 * PADDING);
    }

    /** Whether the description was cut off, so it needs a tooltip. */
    public boolean isCut() {
        return description.endsWith("…");
    }

    /** Draws the card, highlighted while the mouse is over it. */
    public void draw(Canvas canvas, Theme theme, int mouseX, int mouseY) {
        boolean hovered = mouseX >= x && mouseX < x + width && mouseY >= y && mouseY < y + HEIGHT;
        float highlight = hover.update(hovered);
        canvas.rounded(x, y, width, HEIGHT, Theme.mix(theme.card(), theme.cardHover(), highlight));
        canvas.outline(x, y, width, HEIGHT, Theme.alpha(theme.hi(), 0x28 + Math.round(0x40 * highlight)));
        canvas.text(name, x + PADDING, y + 8, theme.text());
        canvas.text(description, x + PADDING, y + 24, theme.muted());
    }
}
