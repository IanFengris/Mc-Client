# Client mod

The in-game features of the launcher: Right Shift opens a menu of modules. One source tree, built for every
release from 1.21 to 26.4.1 with [Stonecutter](https://stonecutter.kikugie.dev). The launcher ships the jars and
loads the matching one on Fabric and Quilt.

## Build and test

```sh
./gradlew buildAll                 # all versions, jars go to ../launcher/src-tauri/resources/client-mod/
./gradlew :1.21.4:compileJava      # one version, much faster while writing code
bash tools/smoke.sh 1.21.4         # play that version in a flat test world (runs until closed)
powershell -File tools/window.ps1 -Version 1.21.4 -Shot shot.png   # screenshot of that game
```

Run `buildAll` before `tauri build`; the jars are not in git.

## Layout

| Path (under `src/main/java/.../mcclient/`) | Contents |
|---|---|
| `ClientMod.java` | Entry point |
| `Platform.java` | Calls that differ between versions, outside of drawing |
| `module/`, `setting/` | What a module is, and its settings |
| `gui/` | Right-Shift menu, settings screen, theme and widgets, see its README |
| `config/` | `config/mcclient.json` |
| `feature/<name>/` | One folder per feature |
| `mixin/<name>/` | The mixins of that feature |

## How to add a module

1. Create `feature/<name>/<Name>.java` with `public static final Module MODULE` (or a subclass of `Module`
   that overrides `tick`). The id is the lower-case name; pass the settings to the constructor.
2. Add one line to `module/Modules.java`.
3. Put mixins in `mixin/<name>/` and list them as `"<name>.SomeMixin"` under `client` in `mcclient.mixins.json`.
   Code outside `mixin/` must never be in that package: the game refuses to load it.
4. Every mixin starts with `if (!<Name>.MODULE.enabled) return;`. No allocations per frame, no file or network
   work on the render thread.
5. Add texts to `lang/en_us.json` and `de_de.json`: `mcclient.<id>`, `mcclient.module.<id>.description` and `mcclient.<id>.<setting>`.
6. Key defaults come from `InputConstants.KEY_*`; check keys with `Platform.isKeyDown`.

## Version differences

Write for 26.4.1 and wrap what differs in Stonecutter comments:

```java
//? if >=1.21.9 {
new way();
//?} else {
/*old way();
*///?}
```

Known breaks: 1.21.2 entity render states, 1.21.5 render pipelines, 1.21.6 GUI rendering, 1.21.9 key input and
world render events, 1.21.11 `ResourceLocation` renamed to `Identifier` (replaced automatically), 26.1 unobfuscated
game and `GuiGraphics` renamed, 26.2 current screen moved to `Gui`, 26.3 new keyboard backend (other key codes).

To check a class of the game, run `javap` on the jars in `~/.gradle/caches/fabric-loom/minecraftMaven/`.

## Adding a Minecraft version

Add it in `settings.gradle.kts` and give it a section in `stonecutter.properties.toml`.
