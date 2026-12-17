package io.github.ianfengris.mcclient.module;

import io.github.ianfengris.mcclient.feature.itemphysics.ItemPhysics;
import io.github.ianfengris.mcclient.feature.particles.Particles;
import java.util.List;

/** Every module, in the order the menu shows them. Add one line per feature. */
public final class Modules {
    public static final List<Module> ALL = List.of(
            ItemPhysics.MODULE,
            Particles.MODULE
    );

    private Modules() {
    }
}
