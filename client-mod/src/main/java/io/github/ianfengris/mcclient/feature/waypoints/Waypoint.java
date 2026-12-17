package io.github.ianfengris.mcclient.feature.waypoints;

/** One saved place. The field names are the JSON format of the waypoint files. */
public final class Waypoint {
    public String name;
    public int x;
    public int y;
    public int z;
    public String dimension;
    public int color;
    public boolean visible = true;

    /** The text of the world label, rebuilt once per tick so drawing does not create strings. */
    transient String label = "";
    transient int distance = -1;

    /** For Gson, so that the defaults above survive a file that leaves a field out. */
    private Waypoint() {
    }

    Waypoint(String name, int x, int y, int z, String dimension, int color) {
        this.name = name;
        this.x = x;
        this.y = y;
        this.z = z;
        this.dimension = dimension;
        this.color = color;
    }
}
