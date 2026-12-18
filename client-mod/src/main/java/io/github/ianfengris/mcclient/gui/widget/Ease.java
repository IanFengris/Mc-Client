package io.github.ianfengris.mcclient.gui.widget;

/** Moves a value between 0 and 1 over 120 ms, for hover and toggle animations. */
final class Ease {
    private static final float DURATION_NANOS = 120_000_000f;
    private float value;
    private long last;

    Ease(boolean on) {
        value = on ? 1 : 0;
    }

    /** Call once per frame; returns where the animation is now. */
    float update(boolean on) {
        long now = System.nanoTime();
        float step = last == 0 ? 0 : (now - last) / DURATION_NANOS;
        last = now;
        value = on ? Math.min(1, value + step) : Math.max(0, value - step);
        return value;
    }
}
