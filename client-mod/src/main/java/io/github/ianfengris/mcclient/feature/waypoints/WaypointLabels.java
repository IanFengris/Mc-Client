package io.github.ianfengris.mcclient.feature.waypoints;

import java.util.List;
import net.minecraft.client.Camera;
import net.minecraft.world.phys.Vec3;

/** Draws the waypoints into the world by projecting their position onto the screen. */
public final class WaypointLabels {
    private WaypointLabels() {
    }

    public static void draw(HudCanvas canvas) {
        List<Waypoint> waypoints = Waypoints.MODULE.here();
        if (waypoints.isEmpty()) {
            return;
        }
        Camera camera = Game.camera();
        Vec3 eye = Game.position(camera);
        double yaw = Math.toRadians(Game.yaw(camera));
        double pitch = Math.toRadians(Game.pitch(camera));
        double sinYaw = Math.sin(yaw);
        double cosYaw = Math.cos(yaw);
        double sinPitch = Math.sin(pitch);
        double cosPitch = Math.cos(pitch);
        // Screen pixels per block at a depth of one block.
        double scale = canvas.height() / 2.0 / Math.tan(Math.toRadians(Game.fov(camera)) / 2);

        for (int i = 0; i < waypoints.size(); i++) {
            Waypoint waypoint = waypoints.get(i);
            if (!waypoint.visible) {
                continue;
            }
            double x = waypoint.x + 0.5 - eye.x;
            double y = waypoint.y + 1.0 - eye.y;
            double z = waypoint.z + 0.5 - eye.z;
            // Into the axes of the camera.
            double forward = -sinYaw * cosPitch * x - sinPitch * y + cosYaw * cosPitch * z;
            if (forward < 0.1) {
                continue;
            }
            double right = -cosYaw * x - sinYaw * z;
            double up = -sinYaw * sinPitch * x + cosPitch * y + cosYaw * sinPitch * z;
            int screenX = (int) (canvas.width() / 2.0 + right / forward * scale);
            int screenY = (int) (canvas.height() / 2.0 - up / forward * scale);
            label(canvas, waypoint, screenX, screenY);
        }
    }

    private static void label(HudCanvas canvas, Waypoint waypoint, int x, int y) {
        int half = HudCanvas.font().width(waypoint.label) / 2;
        if (x + half < 0 || x - half > canvas.width() || y < -20 || y > canvas.height() + 20) {
            return;
        }
        canvas.fill(x - half - 2, y - 14, x + half + 2, y - 3, 0x90000000);
        canvas.text(waypoint.label, x - half, y - 12, 0xFFFFFFFF);
        canvas.fill(x - 3, y - 2, x + 3, y + 4, 0xFF000000);
        canvas.fill(x - 2, y - 1, x + 2, y + 3, waypoint.color);
    }
}
