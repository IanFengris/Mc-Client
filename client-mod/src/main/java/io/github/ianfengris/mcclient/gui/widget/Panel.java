package io.github.ianfengris.mcclient.gui.widget;

import io.github.ianfengris.mcclient.gui.theme.Theme;

/** The glass panel behind a screen: see-through surface colour with a thin tinted border. */
public final class Panel {
    private static final int SURFACE_ALPHA = 0xE0;
    private static final int BORDER_ALPHA = 0x50;

    private Panel() {
    }

    /** Draws the panel into the given rectangle. */
    public static void draw(Canvas canvas, Theme theme, int x, int y, int width, int height) {
        canvas.rounded(x, y, width, height, Theme.alpha(theme.surface(), SURFACE_ALPHA));
        canvas.outline(x, y, width, height, Theme.alpha(theme.hi(), BORDER_ALPHA));
    }
}
