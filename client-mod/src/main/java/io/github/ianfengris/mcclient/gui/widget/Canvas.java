package io.github.ianfengris.mcclient.gui.widget;

import io.github.ianfengris.mcclient.gui.theme.Theme;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Font;
//? if >=26.1 {
import net.minecraft.client.gui.GuiGraphicsExtractor;
//?} else {
/*import net.minecraft.client.gui.GuiGraphics;
*///?}
import net.minecraft.network.chat.Component;

/** The drawing calls of the mod's screens, so only this file knows how each version draws. */
public final class Canvas {
    /** One instance that is handed out again and again, so drawing a frame creates nothing. */
    private static final Canvas SHARED = new Canvas();
    private static final int CORNER = 3;

    //? if >=26.1 {
    private GuiGraphicsExtractor graphics;

    /** The canvas for the frame that is being drawn. */
    public static Canvas of(GuiGraphicsExtractor graphics) {
        SHARED.graphics = graphics;
        return SHARED;
    }
    //?} else {
    /*private GuiGraphics graphics;

    public static Canvas of(GuiGraphics graphics) {
        SHARED.graphics = graphics;
        return SHARED;
    }
    *///?}

    /** The font all texts are drawn and measured with. */
    public static Font font() {
        return Minecraft.getInstance().font;
    }

    /** A plain rectangle. */
    public void fill(int x, int y, int width, int height, int color) {
        graphics.fill(x, y, x + width, y + height, color);
    }

    /** A rectangle with trimmed corners. */
    public void rounded(int x, int y, int width, int height, int color) {
        gradient(x, y, width, height, color, color);
    }

    /** A rounded rectangle that fades from {@code top} to {@code bottom}. */
    public void gradient(int x, int y, int width, int height, int top, int bottom) {
        int corner = corner(width, height);
        for (int row = 0; row < height; row++) {
            int inset = inset(row, height, corner);
            int color = top == bottom ? top : Theme.mix(top, bottom, row / (float) (height - 1));
            fill(x + inset, y + row, width - 2 * inset, 1, color);
        }
    }

    /** The one pixel border of {@link #rounded}, without painting the inside. */
    public void outline(int x, int y, int width, int height, int color) {
        int corner = corner(width, height);
        for (int row = 0; row < height; row++) {
            int inset = inset(row, height, corner);
            if (row == 0 || row == height - 1) {
                fill(x + inset, y + row, width - 2 * inset, 1, color);
                continue;
            }
            // Reaches to where the row nearer the edge begins, so the corner has no holes.
            int nearer = Math.max(inset(row - 1, height, corner), inset(row + 1, height, corner));
            int thickness = Math.max(1, nearer - inset);
            fill(x + inset, y + row, thickness, 1, color);
            fill(x + width - inset - thickness, y + row, thickness, 1, color);
        }
    }

    /** One line of text without a shadow. */
    public void text(String text, int x, int y, int color) {
        //? if >=26.1 {
        graphics.text(font(), text, x, y, color, false);
        //?} else {
        /*graphics.drawString(font(), text, x, y, color, false);
        *///?}
    }

    /** One line of text without a shadow. */
    public void text(Component text, int x, int y, int color) {
        //? if >=26.1 {
        graphics.text(font(), text, x, y, color, false);
        //?} else {
        /*graphics.drawString(font(), text, x, y, color, false);
        *///?}
    }

    /** The text, cut off with "…" when it is wider than {@code width}. Call it once, not every frame. */
    public static String fit(Component text, int width) {
        String full = text.getString();
        if (font().width(full) <= width) {
            return full;
        }
        return font().plainSubstrByWidth(full, width - font().width("…")) + "…";
    }

    private static int corner(int width, int height) {
        return Math.min(CORNER, Math.min(width, height) / 2);
    }

    /** How far a row is pulled in from the sides to make the corner round. */
    private static int inset(int row, int height, int corner) {
        int fromEdge = Math.min(row, height - 1 - row);
        if (fromEdge >= corner) {
            return 0;
        }
        return fromEdge == 0 ? corner : corner - fromEdge - (corner - fromEdge > 1 ? 1 : 0);
    }
}
