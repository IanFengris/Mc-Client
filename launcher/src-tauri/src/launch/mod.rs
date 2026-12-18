//! Prepares an instance and returns the command that starts it.

pub mod args;
mod files;
mod forge;
mod java;
pub mod log_parser;
pub mod process;
mod rules;
mod tree;
mod version;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use self::version::{read_json, Artifact, VersionJson};
use crate::app::APP_NAME;
use crate::auth::Session;
use crate::client_mod;
use crate::error::AppError;
use crate::http::{self, Download};
use crate::instance::{self, Instance, LoaderKind};
use crate::meta::{loaders, mojang};
use crate::paths::{safe_join, Paths};
use crate::settings::Settings;

const DEFAULT_WIDTH: u32 = 854;
const DEFAULT_HEIGHT: u32 = 480;

/// A command ready to be started.
pub struct Prepared {
    /// Program followed by its arguments.
    pub command: Vec<String>,
    pub game_dir: PathBuf,
}

/// Everything preparing needs.
pub struct Job<'a> {
    pub http: &'a reqwest::Client,
    pub paths: &'a Paths,
    pub instance: &'a Instance,
    /// Folder with the in-game client mod jars.
    pub client_mod_dir: Option<&'a Path>,
    /// Server to connect to right after the start.
    pub join_server: Option<&'a str>,
    /// Receives what is being done, and how far it is.
    pub progress: &'a (dyn Fn(&str, usize, usize) + Send + Sync),
}

impl Job<'_> {
    async fn fetch(&self, downloads: Vec<Download>, stage: &str) -> Result<(), AppError> {
        (self.progress)(stage, 0, 0);
        http::download_all(self.http, downloads, |done, total| {
            (self.progress)(stage, done, total)
        })
        .await
    }

    /// The Minecraft version's own JSON, downloaded once.
    async fn vanilla(&self) -> Result<VersionJson, AppError> {
        let id = &self.instance.mc_version;
        let folder = safe_join(&self.paths.versions_dir(), id)?;
        let file = folder.join(format!("{id}.json"));
        if !file.exists() {
            let all = mojang::versions(self.http, &self.paths.cache_dir()).await?;
            let found = all.into_iter().find(|version| &version.id == id);
            let found = found.ok_or_else(|| {
                AppError::Invalid(format!("Minecraft {id} is not in Mojang's version list."))
            })?;
            let download = Download {
                url: found.url,
                path: file.clone(),
                sha1: Some(found.sha1),
                size: None,
            };
            self.fetch(vec![download], "version").await?;
        }
        read_json(&file)
    }

    /// Fabric and Quilt publish a ready-made version JSON.
    async fn profile(&self) -> Result<Option<VersionJson>, AppError> {
        let kind = self.instance.loader.kind;
        if !matches!(kind, LoaderKind::Fabric | LoaderKind::Quilt) {
            return Ok(None);
        }
        let mc = &self.instance.mc_version;
        let loader = self.instance.loader.version.as_deref().unwrap_or_default();
        let url = loaders::profile_url(kind, mc, loader)?;
        let text = http::get_cached(self.http, &self.paths.cache_dir(), &url).await?;
        Ok(Some(serde_json::from_str(&text)?))
    }

    fn client_jar(&self) -> Result<PathBuf, AppError> {
        let id = &self.instance.mc_version;
        Ok(safe_join(&self.paths.versions_dir(), id)?.join(format!("{id}.jar")))
    }

    /// Version JSON, client jar and server download of an installed version, for Horizon.
    pub fn horizon_inputs(&self) -> Result<(PathBuf, PathBuf, Artifact), AppError> {
        let client_jar = self.client_jar()?;
        let version_json = client_jar.with_extension("json");
        let version: VersionJson = read_json(&version_json)?;
        let server = version
            .downloads
            .and_then(|downloads| downloads.server)
            .ok_or_else(|| AppError::Invalid("This version has no server download.".into()))?;
        Ok((version_json, client_jar, server))
    }

    async fn java(&self, version: &VersionJson) -> Result<PathBuf, AppError> {
        if let Some(path) = &self.instance.options.java_path {
            return Ok(path.clone());
        }
        let component = version
            .java_version
            .as_ref()
            .map_or("jre-legacy", |java| java.component.as_str());
        (self.progress)("java", 0, 0);
        java::install(
            self.http,
            &self.paths.cache_dir(),
            &self.paths.java_dir(),
            component,
            |done, total| (self.progress)("java", done, total),
        )
        .await
    }

    fn client_mod_argument(&self) -> Option<String> {
        if !self.instance.options.client_mod {
            return None;
        }
        client_mod::jvm_arg(
            self.client_mod_dir?,
            &self.instance.mc_version,
            self.instance.loader.kind,
        )
    }

    /// Downloads everything and builds the final command.
    pub async fn prepare(
        &self,
        settings: &Settings,
        session: &Session,
    ) -> Result<Prepared, AppError> {
        let vanilla = self.vanilla().await?;
        let java = self.java(&vanilla).await?;
        let client_jar = self.client_jar()?;
        let client = vanilla
            .downloads
            .as_ref()
            .ok_or_else(|| AppError::Invalid("This version has no client download.".into()))?
            .client
            .clone();
        let download = Download {
            url: client.url,
            path: client_jar.clone(),
            sha1: client.sha1,
            size: client.size,
        };
        self.fetch(vec![download], "game").await?;

        let version = match self.instance.loader.kind {
            LoaderKind::Vanilla => vanilla,
            LoaderKind::Forge => {
                (self.progress)("forge", 0, 0);
                let forge = forge::install(
                    self.http,
                    forge::Install {
                        paths: self.paths,
                        forge_version: self.instance.loader.version.as_deref().unwrap_or_default(),
                        mc_version: &self.instance.mc_version,
                        client_jar: &client_jar,
                        java: &java,
                    },
                )
                .await?;
                forge.merge_onto(vanilla)
            }
            _ => match self.profile().await? {
                Some(profile) => profile.merge_onto(vanilla),
                None => vanilla,
            },
        };

        let libraries = files::libraries(&version, &self.paths.libraries_dir())?;
        self.fetch(libraries.downloads, "libraries").await?;

        let assets_dir = self.paths.assets_dir();
        let index = version
            .asset_index
            .as_ref()
            .ok_or_else(|| AppError::Invalid("This version lists no assets.".into()))?;
        let index_file = safe_join(&assets_dir.join("indexes"), &format!("{}.json", index.id))?;
        let download = Download {
            url: index.url.clone(),
            path: index_file.clone(),
            sha1: index.sha1.clone(),
            size: index.size,
        };
        self.fetch(vec![download], "assets").await?;
        self.fetch(files::assets(&index_file, &assets_dir)?, "assets")
            .await?;

        let instance_dir = instance::dir(self.paths, &self.instance.id)?;
        let game_dir = instance_dir.join("minecraft");
        std::fs::create_dir_all(&game_dir)?;
        let game_assets = files::copy_legacy_assets(&index_file, &assets_dir, &game_dir)?;
        let log_config = self.log_config(&version).await?;
        let natives = instance_dir.join("natives");
        files::extract_natives(&libraries.natives, &natives)?;

        let mut classpath = libraries.classpath;
        classpath.push(client_jar);
        let separator = if cfg!(windows) { ";" } else { ":" };
        let classpath: Vec<String> = classpath.iter().map(|p| p.display().to_string()).collect();

        let options = &self.instance.options;
        let text = |path: &Path| path.display().to_string();
        let values = HashMap::from([
            ("java", text(&java)),
            (
                "min_memory",
                options
                    .min_mem_mb
                    .unwrap_or(settings.default_min_mem_mb)
                    .to_string(),
            ),
            (
                "max_memory",
                options
                    .max_mem_mb
                    .unwrap_or(settings.default_max_mem_mb)
                    .to_string(),
            ),
            ("log_config", log_config),
            ("auth_player_name", session.name.clone()),
            ("auth_uuid", session.uuid.replace('-', "")),
            ("auth_access_token", session.access_token.clone()),
            ("auth_session", session.access_token.clone()),
            ("auth_xuid", String::new()),
            ("clientid", String::new()),
            ("user_type", session.user_type.to_string()),
            ("user_properties", "{}".to_string()),
            // The client jar is named after this, which Forge relies on.
            ("version_name", self.instance.mc_version.clone()),
            (
                "version_type",
                version.kind.clone().unwrap_or_else(|| "release".into()),
            ),
            ("game_directory", text(&game_dir)),
            ("assets_root", text(&assets_dir)),
            ("game_assets", text(&game_assets)),
            ("assets_index_name", index.id.clone()),
            ("natives_directory", text(&natives)),
            ("library_directory", text(&self.paths.libraries_dir())),
            ("classpath", classpath.join(separator)),
            ("classpath_separator", separator.to_string()),
            ("launcher_name", APP_NAME.to_string()),
            ("launcher_version", env!("CARGO_PKG_VERSION").to_string()),
            (
                "resolution_width",
                options.width.unwrap_or(DEFAULT_WIDTH).to_string(),
            ),
            (
                "resolution_height",
                options.height.unwrap_or(DEFAULT_HEIGHT).to_string(),
            ),
        ]);

        let template = match &options.command_override {
            Some(custom) if !custom.is_empty() => custom.clone(),
            _ => args::template(&version, options)?,
        };
        let mut command: Vec<String> = template
            .iter()
            .map(|argument| args::substitute(argument, &values))
            .collect();
        if let Some(address) = self.join_server {
            command.extend(args::join_server(&version, address)?);
        }
        // Right after Java itself, so it also reaches a custom start command.
        if let Some(argument) = self.client_mod_argument() {
            command.insert(1.min(command.len()), argument);
            // Only colours are lost if this fails, so the game still starts.
            if let Err(error) = client_mod::write_theme(&game_dir, settings) {
                eprintln!("Could not write the in-game theme: {error}");
            }
        }
        Ok(Prepared { command, game_dir })
    }

    /// Downloads Mojang's log settings and returns their path.
    async fn log_config(&self, version: &VersionJson) -> Result<String, AppError> {
        let file = version
            .logging
            .as_ref()
            .map(|logging| &logging["client"]["file"]);
        let Some((id, url)) = file.and_then(|f| Some((f["id"].as_str()?, f["url"].as_str()?)))
        else {
            return Ok(String::new());
        };
        let path = safe_join(&self.paths.assets_dir().join("log_configs"), id)?;
        let download = Download {
            url: url.to_string(),
            path: path.clone(),
            sha1: file.and_then(|f| f["sha1"].as_str()).map(str::to_string),
            size: file.and_then(|f| f["size"].as_u64()),
        };
        self.fetch(vec![download], "assets").await?;
        Ok(path.display().to_string())
    }

    /// The generated command with placeholders, for the editor in the settings.
    pub async fn preview(&self) -> Result<Vec<String>, AppError> {
        let vanilla = self.vanilla().await?;
        let version = match self.instance.loader.kind {
            LoaderKind::Forge => {
                let loader = self.instance.loader.version.as_deref().unwrap_or_default();
                let file = forge::version_file(self.paths, loader)?;
                if !file.exists() {
                    return Err(AppError::Invalid(
                        "Start this Forge instance once, then the command can be shown.".into(),
                    ));
                }
                read_json::<VersionJson>(&file)?.merge_onto(vanilla)
            }
            _ => match self.profile().await? {
                Some(profile) => profile.merge_onto(vanilla),
                None => vanilla,
            },
        };
        args::template(&version, &self.instance.options)
    }
}
