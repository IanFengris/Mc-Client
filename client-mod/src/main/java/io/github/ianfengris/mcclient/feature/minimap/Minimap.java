package io.github.ianfengris.mcclient.feature.minimap;

import io.github.ianfengris.mcclient.feature.waypoints.HudCanvas;
import io.github.ianfengris.mcclient.feature.waypoints.Waypoint;
import io.github.ianfengris.mcclient.feature.waypoints.Waypoints;
import io.github.ianfengris.mcclient.module.Module;
import io.github.ianfengris.mcclient.setting.BoolSetting;
import io.github.ianfengris.mcclient.setting.NumberSetting;
import java.lang.ref.WeakReference;
import java.util.List;
import net.minecraft.client.Minecraft;
import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.core.BlockPos;

/** A map of the loaded chunks around the player in a corner of the screen. */
public final class Minimap extends Module {
    private static final NumberSetting SIZE = new NumberSetting("size", 96, 64, MapTexture.SIZE, 16);
    /** Screen pixels per block. */
    private static final NumberSetting ZOOM = new NumberSetting("zoom", 1, 1, 4, 1);
    private static final BoolSetting RIGHT = new BoolSetting("right", true);
    private static final BoolSetting BOTTOM = new BoolSetting("bottom", false);
    private static final BoolSetting ROTATE = new BoolSetting("rotate", false);
    private static final BoolSetting COORDINATES = new BoolSetting("coordinates", true);
    private static final int MARGIN = 4;
    public static final Minimap MODULE = new Minimap();

    private final ChunkColors colors = new ChunkColors();
    private WeakReference<ClientLevel> level = new WeakReference<>(null);
    private MapTexture texture;
    /** The size the texture was last drawn for, 0 before the first time. */
    private int drawnSize;
    private String coordinates = "";
    private BlockPos coordinatesAt;
    // The world direction that is up on the map.
    private double upX;
    private double upZ;

    private Minimap() {
        super("minimap", SIZE, ZOOM, RIGHT, BOTTOM, ROTATE, COORDINATES);
    }

    @Override
    public void tick(Minecraft client) {
        LocalPlayer player = client.player;
        if (client.level == null || player == null) {
            drawnSize = 0;
            return;
        }
        if (level.get() != client.level) {
            level = new WeakReference<>(client.level);
            colors.clear();
        }
        if (texture == null) {
            texture = new MapTexture();
        }
        int size = (int) SIZE.value;
        int zoom = (int) ZOOM.value;
        // The corners of a turned map reach further out than its sides.
        int radius = (int) (size * (ROTATE.value ? 0.71 : 0.5) / zoom) / 16 + 1;
        colors.update(client.level, player.getBlockX(), player.getBlockY(), player.getBlockZ(), radius);
        compose(player, size, zoom);
        texture.upload();
        drawnSize = size;

        BlockPos pos = player.blockPosition();
        if (!pos.equals(coordinatesAt)) {
            coordinatesAt = pos;
            coordinates = pos.getX() + " " + pos.getY() + " " + pos.getZ();
        }
    }

    private void compose(LocalPlayer player, int size, int zoom) {
        double yaw = Math.toRadians(player.getYRot());
        double lookX = -Math.sin(yaw);
        double lookZ = Math.cos(yaw);
        // Up on the map is north, or where the player looks.
        upX = ROTATE.value ? lookX : 0;
        upZ = ROTATE.value ? lookZ : -1;
        double half = size / 2.0;
        for (int py = 0; py < size; py++) {
            double up = (half - py - 0.5) / zoom;
            for (int px = 0; px < size; px++) {
                double right = (px + 0.5 - half) / zoom;
                // Right on the map is "up" turned a quarter clockwise: (-upZ, upX).
                double x = player.getX() - upZ * right + upX * up;
                double z = player.getZ() + upX * right + upZ * up;
                boolean border = px == 0 || py == 0 || px == size - 1 || py == size - 1;
                texture.set(px, py, border ? 0xFF000000 : colors.color((int) Math.floor(x), (int) Math.floor(z)));
            }
        }
        if (Waypoints.MODULE.enabled) {
            drawWaypoints(player, size, zoom);
        }
        // The arrow points where the player looks, which on a turned map is always up.
        drawArrow(size / 2, -upZ * lookX + upX * lookZ, -(upX * lookX + upZ * lookZ));
    }

    private void drawWaypoints(LocalPlayer player, int size, int zoom) {
        List<Waypoint> waypoints = Waypoints.MODULE.here();
        for (int i = 0; i < waypoints.size(); i++) {
            Waypoint waypoint = waypoints.get(i);
            if (!waypoint.visible) {
                continue;
            }
            double x = waypoint.x + 0.5 - player.getX();
            double z = waypoint.z + 0.5 - player.getZ();
            double right = (-upZ * x + upX * z) * zoom;
            double down = -(upX * x + upZ * z) * zoom;
            // A waypoint outside the map stays at the edge, in its direction.
            double out = Math.max(Math.abs(right), Math.abs(down)) / (size / 2.0 - 3);
            if (out > 1) {
                right /= out;
                down /= out;
            }
            int px = (int) Math.floor(size / 2.0 + right);
            int py = (int) Math.floor(size / 2.0 + down);
            for (int dy = -2; dy <= 2; dy++) {
                for (int dx = -2; dx <= 2; dx++) {
                    boolean edge = Math.abs(dx) == 2 || Math.abs(dy) == 2;
                    texture.set(px + dx, py + dy, edge ? 0xFF000000 : waypoint.color);
                }
            }
        }
    }

    /** A white triangle with a black rim, pointing in the given direction. */
    private void drawArrow(int center, double directionX, double directionY) {
        for (int dy = -8; dy <= 8; dy++) {
            for (int dx = -8; dx <= 8; dx++) {
                double along = dx * directionX + dy * directionY;
                double aside = Math.abs(dy * directionX - dx * directionY);
                if (along >= -4 && along <= 5 && aside <= (5 - along) * 0.5) {
                    texture.set(center + dx, center + dy, 0xFFFFFFFF);
                } else if (along >= -5 && along <= 7 && aside <= (7 - along) * 0.55) {
                    texture.set(center + dx, center + dy, 0xFF000000);
                }
            }
        }
    }

    public void draw(HudCanvas canvas) {
        if (drawnSize == 0) {
            return;
        }
        int size = drawnSize;
        int x = RIGHT.value ? canvas.width() - size - MARGIN : MARGIN;
        int y = BOTTOM.value ? canvas.height() - size - MARGIN : MARGIN;
        canvas.texture(MapTexture.ID, x, y, size, MapTexture.SIZE);
        if (COORDINATES.value) {
            int textX = x + (size - HudCanvas.font().width(coordinates)) / 2;
            canvas.text(coordinates, textX, BOTTOM.value ? y - 11 : y + size + 3, 0xFFFFFFFF);
        }
    }
}
