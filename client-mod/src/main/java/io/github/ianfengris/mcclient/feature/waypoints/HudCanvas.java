package io.github.ianfengris.mcclient.feature.waypoints;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Font;
//? if >=26.1 {
import net.minecraft.client.gui.GuiGraphicsExtractor;
//?} else {
/*import net.minecraft.client.gui.GuiGraphics;
*///?}
//? if >=26.4 {
import net.minecraft.client.gui.GuiPipeline;
//?} else if >=1.21.6 {
/*import net.minecraft.client.renderer.RenderPipelines;
*///?} else if >=1.21.2 {
/*import net.minecraft.client.renderer.RenderType;
*///?}
import net.minecraft.resources.Identifier;

/** The few HUD drawing calls we need. One instance is reused, so drawing allocates nothing of its own. */
public final class HudCanvas {
    //? if >=26.1 {
    private GuiGraphicsExtractor graphics;

    public HudCanvas of(GuiGraphicsExtractor target) {
        graphics = target;
        return this;
    }
    //?} else {
    /*private GuiGraphics graphics;

    public HudCanvas of(GuiGraphics target) {
        graphics = target;
        return this;
    }
    *///?}

    public int width() {
        return graphics.guiWidth();
    }

    public int height() {
        return graphics.guiHeight();
    }

    public static Font font() {
        return Minecraft.getInstance().font;
    }

    public void fill(int left, int top, int right, int bottom, int argb) {
        graphics.fill(left, top, right, bottom, argb);
    }

    public void text(String text, int x, int y, int argb) {
        //? if >=26.1 {
        graphics.text(font(), text, x, y, argb);
        //?} else {
        /*graphics.drawString(font(), text, x, y, argb);
        *///?}
    }

    /** Draws the top left {@code size} by {@code size} pixels of a square texture, one to one. */
    public void texture(Identifier id, int x, int y, int size, int textureSize) {
        //? if >=26.4 {
        graphics.blit(GuiPipeline.TEXTURED, id, x, y, 0, 0, size, size, textureSize, textureSize);
        //?} else if >=1.21.6 {
        /*graphics.blit(RenderPipelines.GUI_TEXTURED, id, x, y, 0, 0, size, size, textureSize, textureSize);
        *///?} else if >=1.21.2 {
        /*graphics.blit(RenderType::guiTextured, id, x, y, 0, 0, size, size, textureSize, textureSize);
        *///?} else {
        /*graphics.blit(id, x, y, 0, 0, size, size, textureSize, textureSize);
        *///?}
    }
}
