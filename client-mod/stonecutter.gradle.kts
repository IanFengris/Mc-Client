plugins {
    id("dev.kikugie.stonecutter")
}

stonecutter active "26.4.1"

stonecutter parameters {
    replacements {
        // Mojang renamed this class in 1.21.11.
        string(current.parsed >= "1.21.11") {
            replace("ResourceLocation", "Identifier")
        }
    }
}

// Builds every version and puts the jars where the launcher bundles them from.
tasks.register<Sync>("buildAll") {
    group = "build"
    into(layout.projectDirectory.dir("../launcher/src-tauri/resources/client-mod"))
    preserve { include(".gitkeep") }
    stonecutter.tree.nodes.forEach { node ->
        from(node.project.tasks.named("collectJar"))
    }
}
