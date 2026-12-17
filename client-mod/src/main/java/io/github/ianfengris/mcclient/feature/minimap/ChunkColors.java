package io.github.ianfengris.mcclient.feature.minimap;

import it.unimi.dsi.fastutil.longs.Long2ObjectMap;
import it.unimi.dsi.fastutil.longs.Long2ObjectOpenHashMap;
import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.core.BlockPos;
import net.minecraft.tags.FluidTags;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.chunk.LevelChunk;
import net.minecraft.world.level.levelgen.Heightmap;

/** The map colours of loaded chunks, computed a few chunks per tick. */
final class ChunkColors {
    static final int UNKNOWN = 0xFF202020;
    private static final int CHUNKS_PER_TICK = 8;

    private final Long2ObjectOpenHashMap<int[]> chunks = new Long2ObjectOpenHashMap<>();
    private final BlockPos.MutableBlockPos pos = new BlockPos.MutableBlockPos();
    private int refresh;
    private int ticks;
    private int ceilingLayer;
    // The last chunk looked up: neighbouring pixels are almost always in the same one.
    private long lastKey;
    private int[] last;

    void clear() {
        chunks.clear();
        last = null;
    }

    private static long key(int chunkX, int chunkZ) {
        return (chunkX & 0xFFFFFFFFL) | (long) chunkZ << 32;
    }

    /** The colour of a block column, or {@link #UNKNOWN}. */
    int color(int x, int z) {
        long key = key(x >> 4, z >> 4);
        if (last == null || key != lastKey) {
            lastKey = key;
            last = chunks.get(key);
        }
        return last == null ? UNKNOWN : last[(z & 15) << 4 | (x & 15)];
    }

    /**
     * Fills missing chunks nearest first; when there is nothing to fill, redoes one to pick up changes.
     * shortcut: a block change can take as many ticks to show as there are chunks on the map (about 36 s
     * at the largest size), listen for block updates if that bothers anyone.
     */
    void update(ClientLevel level, int playerX, int playerY, int playerZ, int radius) {
        if (level.dimensionType().hasCeiling()) {
            // Below a ceiling the map shows the layer around the player instead of the roof.
            int layer = Math.floorDiv(playerY, 8) * 8 + 8;
            if (layer != ceilingLayer) {
                ceilingLayer = layer;
                clear();
            }
        }
        int centerX = playerX >> 4;
        int centerZ = playerZ >> 4;
        int budget = CHUNKS_PER_TICK;
        for (int ring = 0; ring <= radius && budget > 0; ring++) {
            for (int dz = -ring; dz <= ring && budget > 0; dz++) {
                // Between the top and bottom row of a ring only its two ends are new.
                int step = Math.abs(dz) == ring ? 1 : ring * 2;
                for (int dx = -ring; dx <= ring && budget > 0; dx += step) {
                    if (!chunks.containsKey(key(centerX + dx, centerZ + dz))
                            && compute(level, centerX + dx, centerZ + dz)) {
                        budget--;
                    }
                }
            }
        }
        if (budget == CHUNKS_PER_TICK) {
            int side = radius * 2 + 1;
            refresh = (refresh + 1) % (side * side);
            compute(level, centerX + refresh % side - radius, centerZ + refresh / side - radius);
        }
        if (++ticks % 100 == 0) {
            forget(centerX, centerZ, radius + 2);
        }
    }

    private void forget(int centerX, int centerZ, int radius) {
        var entries = chunks.long2ObjectEntrySet().iterator();
        while (entries.hasNext()) {
            Long2ObjectMap.Entry<int[]> entry = entries.next();
            long key = entry.getLongKey();
            if (Math.abs((int) key - centerX) > radius || Math.abs((int) (key >> 32) - centerZ) > radius) {
                entries.remove();
            }
        }
        last = null;
    }

    private boolean compute(ClientLevel level, int chunkX, int chunkZ) {
        LevelChunk chunk = level.getChunkSource().getChunk(chunkX, chunkZ, false);
        if (chunk == null) {
            return false;
        }
        LevelChunk north = level.getChunkSource().getChunk(chunkX, chunkZ - 1, false);
        int[] colors = chunks.computeIfAbsent(key(chunkX, chunkZ), key -> new int[256]);
        last = null;
        boolean ceiling = level.dimensionType().hasCeiling();
        //? if >=1.21.2 {
        int bottom = level.getMinY();
        //?} else {
        /*int bottom = level.getMinBuildHeight();
        *///?}
        for (int x = 0; x < 16; x++) {
            // Each column is compared with its northern neighbour, which gives the relief.
            int northHeight = north == null || ceiling ? Integer.MIN_VALUE
                    : north.getHeight(Heightmap.Types.WORLD_SURFACE, x, 15);
            for (int z = 0; z < 16; z++) {
                int y = ceiling ? ceilingLayer : chunk.getHeight(Heightmap.Types.WORLD_SURFACE, x, z);
                pos.set(chunkX * 16 + x, y, chunkZ * 16 + z);
                BlockState state = chunk.getBlockState(pos);
                // Down to the first block that has a map colour: glass, air and the like have none.
                while (state.getMapColor(level, pos).col == 0 && pos.getY() > bottom) {
                    state = chunk.getBlockState(pos.move(0, -1, 0));
                }
                int height = pos.getY();
                int rgb = state.getMapColor(level, pos).col;
                int brightness;
                if (state.getFluidState().is(FluidTags.WATER)) {
                    int depth = 1;
                    while (depth < 10 && chunk.getBlockState(pos.move(0, -1, 0)).getFluidState().is(FluidTags.WATER)) {
                        depth++;
                    }
                    brightness = 256 - depth * 12;
                } else if (northHeight == Integer.MIN_VALUE || height == northHeight) {
                    brightness = 220;
                } else {
                    brightness = height > northHeight ? 256 : 180;
                }
                northHeight = height;
                colors[z << 4 | x] = rgb == 0 ? UNKNOWN : shade(rgb, brightness);
            }
        }
        return true;
    }

    private static int shade(int rgb, int brightness) {
        int red = (rgb >> 16 & 255) * brightness >> 8;
        int green = (rgb >> 8 & 255) * brightness >> 8;
        int blue = (rgb & 255) * brightness >> 8;
        return 0xFF000000 | red << 16 | green << 8 | blue;
    }
}
