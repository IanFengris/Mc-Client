use std::collections::HashMap;

use super::*;
use crate::content::modrinth::Hosted;
use crate::instance::{self, export};

fn temp_paths(name: &str) -> Paths {
    let folder = std::env::temp_dir().join(format!("mcclient-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    Paths::load(folder).unwrap()
}

/// An instance with one hosted mod, one local mod, a config and a world.
fn source(paths: &Paths) -> (Instance, PathBuf) {
    let setup = Setup {
        name: "Source".into(),
        kind: Kind::Java,
        mc_version: "1.21.4".into(),
        loader: Loader {
            kind: LoaderKind::Fabric,
            version: Some("0.16.10".into()),
        },
    };
    let mut instance = instance::create(paths, setup).unwrap();
    instance.options.wrapper = Some("evil".into());
    instance.options.env.insert("TOKEN".into(), "x".into());
    instance.options.max_mem_mb = Some(2048);
    let game = instance::dir(paths, &instance.id)
        .unwrap()
        .join("minecraft");
    for (name, text) in [
        ("mods/hosted.jar", "hosted"),
        ("mods/local.jar", "local"),
        ("config/a.txt", "config"),
        ("saves/world/level.dat", "world"),
    ] {
        let path = game.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    (instance, game)
}

#[test]
fn an_exported_mrpack_imports_again() {
    let paths = temp_paths("mrpack");
    let (instance, game) = source(&paths);
    let files = export::selected_files(&game, &["saves".into()]).unwrap();
    let hashes = export::hashes(&files).unwrap();
    let url = "https://cdn.modrinth.com/data/x/hosted.jar";
    let hosted = HashMap::from([(
        hashes["mods/hosted.jar"].clone(),
        Hosted {
            url: url.into(),
            sha512: "ab".into(),
            size: 6,
        },
    )]);
    let pack = paths.root().join("pack.mrpack");
    export::write_mrpack(&instance, "1.0", files, &hashes, &hosted, &pack).unwrap();

    let mut archive = Archive::open(&pack).unwrap();
    let plan = read_plan(&mut archive).unwrap();
    assert_eq!(
        (plan.name.as_str(), plan.mc_version.as_str()),
        ("Source", "1.21.4")
    );
    assert_eq!(plan.loader, Some((LoaderKind::Fabric, "0.16.10".into())));
    assert_eq!(plan.downloads.len(), 1);
    assert_eq!(plan.downloads[0].path, "mods/hosted.jar");
    assert_eq!(plan.downloads[0].url, url);

    let target = paths.root().join("unpacked");
    unpack(archive, &plan.folders, &target).unwrap();
    assert_eq!(
        fs::read_to_string(target.join("mods/local.jar")).unwrap(),
        "local"
    );
    assert!(target.join("config/a.txt").exists());
    assert!(!target.join("mods/hosted.jar").exists() && !target.join("saves").exists());
}

#[tokio::test]
async fn our_own_zip_imports_without_the_commands() {
    let paths = temp_paths("own-zip");
    let (instance, game) = source(&paths);
    let zip = paths.root().join("own.zip");
    let files = export::selected_files(&game, &[]).unwrap();
    export::write_zip(&instance, &files, &zip).unwrap();

    let http = reqwest::Client::new();
    let imported = import(&http, &paths, &zip, |_, _, _| {}).await.unwrap();
    let copy = imported.instance;
    assert_ne!(copy.id, instance.id);
    assert_eq!(copy.loader, instance.loader);
    assert_eq!(copy.options.max_mem_mb, Some(2048));
    assert_eq!(copy.options.wrapper, None);
    assert!(copy.options.env.is_empty());
    let world = instance::dir(&paths, &copy.id)
        .unwrap()
        .join("minecraft/saves/world/level.dat");
    assert_eq!(fs::read_to_string(world).unwrap(), "world");
}

#[test]
fn unknown_loaders_are_refused() {
    let found = loader_from([("neoforge".into(), "1".into())]);
    assert_eq!(found.unwrap_err().to_string(), "Unsupported mod loader");
}

#[test]
fn a_prism_export_is_read() {
    use std::io::Write;
    let paths = temp_paths("prism");
    fs::create_dir_all(paths.root()).unwrap();
    let file = paths.root().join("prism.zip");
    let mut zip = zip::ZipWriter::new(fs::File::create(&file).unwrap());
    let pack = r#"{"components":[{"uid":"org.lwjgl3","version":"3"},
        {"uid":"net.minecraft","version":"1.20.1"},
        {"uid":"net.minecraftforge","version":"47.2.0"}]}"#;
    for (name, text) in [
        ("Pack/mmc-pack.json", pack),
        ("Pack/instance.cfg", "name=My pack\n"),
        ("Pack/.minecraft/options.txt", "x"),
    ] {
        zip.start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(text.as_bytes()).unwrap();
    }
    zip.finish().unwrap();

    let plan = read_plan(&mut Archive::open(&file).unwrap()).unwrap();
    assert_eq!(
        (plan.name.as_str(), plan.mc_version.as_str()),
        ("My pack", "1.20.1")
    );
    assert_eq!(plan.loader, Some((LoaderKind::Forge, "47.2.0".into())));
    assert_eq!(plan.folders[0], "Pack/.minecraft/");
}

#[test]
fn an_export_refuses_names_that_import_would_reject() {
    let paths = temp_paths("bad-name");
    let game = paths.root().join("game");
    fs::create_dir_all(&game).unwrap();
    fs::write(game.join("nul .txt"), "x").ok();
    fs::write(game.join("fine.txt"), "x").unwrap();
    // Windows may refuse to create the device-like name; then there is nothing to check.
    if fs::read_dir(&game).unwrap().count() == 2 {
        assert!(export::selected_files(&game, &[]).is_err());
    }
    assert!(export::selected_files(&game, &["nul .txt".into()]).is_ok());
}
