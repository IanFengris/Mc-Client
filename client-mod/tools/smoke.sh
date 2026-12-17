#!/usr/bin/env bash
# Starts a development game of one version straight in a flat test world, with the mod loaded.
# Usage (from client-mod): bash tools/smoke.sh 1.21.4     The game runs until you close it.
# Put a config/mcclient.json into versions/<v>/run to start with modules switched on.
set -e
v=${1:?usage: tools/smoke.sh <minecraft version>}
cd "$(dirname "$0")/.."
run=versions/$v/run

case $v in
    26.*) java=java ;;
    *) java=$(ls -d "$HOME"/.gradle/jdks/*21*/bin/java.exe "$HOME"/.gradle/jdks/*21*/bin/java 2>/dev/null | head -1) ;;
esac

# The first time, let the dedicated server of this version generate the world.
if [ ! -d "$run/saves/test" ]; then
    jar=$HOME/.gradle/caches/fabric-loom/$v/minecraft-server.jar
    [ -f "$jar" ] || ./gradlew ":$v:compileJava" -q
    world=$(mktemp -d)
    echo eula=true > "$world/eula.txt"
    printf 'level-name=test\nlevel-type=minecraft:flat\ngamemode=creative\nserver-port=%s\nonline-mode=false\n' \
        $((20000 + RANDOM % 20000)) > "$world/server.properties"
    (
        cd "$world"
        { until grep -q 'Done (' server.log 2>/dev/null; do sleep 1; done; echo stop; } |
            "$java" -jar "$(cygpath -w "$jar" 2>/dev/null || echo "$jar")" nogui > server.log
    )
    mkdir -p "$run/saves"
    cp -r "$world/test" "$run/saves/"
    rm -rf "$world"
fi

[ -f "$run/options.txt" ] || printf 'pauseOnLostFocus:false\nonboardAccessibility:false\n' > "$run/options.txt"
exec ./gradlew ":$v:runClient" --args="--quickPlaySingleplayer test" --console=plain
