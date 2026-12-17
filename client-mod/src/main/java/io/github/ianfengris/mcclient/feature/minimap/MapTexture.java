package io.github.ianfengris.mcclient.feature.minimap;

import com.mojang.blaze3d.platform.NativeImage;
//? if >=26.4 {
import com.mojang.blaze3d.systems.RenderSystem;
//?}
import net.minecraft.client.Minecraft;
//? if >=26.4 {
import net.minecraft.client.renderer.texture.ExternalTextureProvider;
import net.minecraft.client.renderer.texture.TextureResources;
//?} else {
/*import net.minecraft.client.renderer.texture.DynamicTexture;
*///?}
import net.minecraft.resources.Identifier;

/** The one texture of the minimap, uploaded again only when a pixel changed. */
final class MapTexture {
    static final int SIZE = 256;
    static final Identifier ID = Identifier.fromNamespaceAndPath("mcclient", "minimap");

    private final NativeImage image = new NativeImage(SIZE, SIZE, true);
    /** What the image holds, to notice changes without reading it back. */
    private final int[] pixels = new int[SIZE * SIZE];
    private boolean changed;
    //? if >=26.4 {
    private final TextureResources texture;
    //?} else {
    /*private final DynamicTexture texture;
    *///?}

    /** Must be created on the render thread. */
    MapTexture() {
        //? if >=26.4 {
        texture = TextureResources.from2dImage(() -> "mcclient minimap", image);
        Minecraft.getInstance().getTextureManager().registerProvider(ID, new ExternalTextureProvider(texture));
        //?} else if >=1.21.5 {
        /*texture = new DynamicTexture(() -> "mcclient minimap", image);
        Minecraft.getInstance().getTextureManager().register(ID, texture);
        *///?} else {
        /*texture = new DynamicTexture(image);
        Minecraft.getInstance().getTextureManager().register(ID, texture);
        *///?}
    }

    void set(int x, int y, int argb) {
        if (x < 0 || y < 0 || x >= SIZE || y >= SIZE || pixels[y * SIZE + x] == argb) {
            return;
        }
        pixels[y * SIZE + x] = argb;
        changed = true;
        //? if >=1.21.2 {
        image.setPixel(x, y, argb);
        //?} else {
        /*// This old method wants alpha, blue, green, red.
        image.setPixelRGBA(x, y, argb & 0xFF00FF00 | (argb & 0xFF) << 16 | argb >> 16 & 0xFF);
        *///?}
    }

    void upload() {
        if (!changed) {
            return;
        }
        changed = false;
        //? if >=26.4 {
        image.writeToGpuTexture(RenderSystem.getDevice().createCommandEncoder(), texture.texture());
        //?} else {
        /*texture.upload();
        *///?}
    }
}
