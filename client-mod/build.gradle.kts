plugins {
    id("dev.kikugie.loom-back-compat")
}

val minecraft = sc.current.version
version = "${sc.properties["mod.version"]}+$minecraft"
base.archivesName = sc.properties["mod.id"]

val javaRelease = if (sc.current.parsed >= "26.1") 25 else 21

dependencies {
    minecraft("com.mojang:minecraft:$minecraft")
    loomx.applyMojangMappings()
    modImplementation("net.fabricmc:fabric-loader:${sc.properties["deps.fabric_loader"]}")

    // Only the Fabric API modules the mod uses; they are packed into the jar.
    for (name in listOf("fabric-api-base", "fabric-lifecycle-events-v1", "fabric-resource-loader-v0")) {
        val module = fabricApi.module(name, sc.properties["deps.fabric_api"])
        modImplementation(module)
        include(module)
    }
}

java {
    toolchain.languageVersion = JavaLanguageVersion.of(javaRelease)
}

tasks {
    processResources {
        val props = mapOf(
            "version" to project.version,
            "minecraft" to minecraft,
            "java" to javaRelease,
        )
        inputs.properties(props)
        filesMatching(listOf("fabric.mod.json", "*.mixins.json")) { expand(props) }
    }

    register<Copy>("collectJar") {
        from(loomx.modJar.flatMap { it.archiveFile })
        into(layout.buildDirectory.dir("collected"))
        rename { "mcclient-$minecraft.jar" }
    }
}
