//! Starts the game itself through Horizon's Launch API (`docs/api/launch-guide.md` upstream).

use std::path::{Path, PathBuf};

use super::release::{self, Build};
use super::{Context, Start};
use crate::auth::{session, Account};
use crate::error::AppError;
use crate::http::Download;
use crate::instance::options::Options;
use crate::instance::Instance;
use crate::launch::{process, Job, Prepared};
use crate::paths::Paths;

const ARCHIVE_ROOT: &str = if cfg!(windows) {
    "horizon-windows-x64"
} else {
    "horizon-linux-x86_64"
};
const SUFFIX: &str = if cfg!(windows) { ".exe" } else { "" };
const DEFAULT_WIDTH: u32 = 854;
const DEFAULT_HEIGHT: u32 = 480;

/// The files of one Horizon build and the resources prepared for it.
struct Game {
    client: PathBuf,
    preparer: PathBuf,
    /// Made from the player's Minecraft; one folder serves every instance.
    resources: PathBuf,
}

impl Game {
    fn new(paths: &Paths, build: &Build) -> Result<Self, AppError> {
        let root = release::folder(paths, build)?.join(ARCHIVE_ROOT);
        Ok(Self {
            client: root.join(format!("horizon-client{SUFFIX}")),
            preparer: root.join(format!("horizon-prepare{SUFFIX}")),
            resources: paths.horizon_dir().join("prepared"),
        })
    }

    fn client_command(&self, game_dir: &Path, options: &Options) -> Vec<String> {
        let text = |path: &Path| path.display().to_string();
        let width = options.width.unwrap_or(DEFAULT_WIDTH).to_string();
        let height = options.height.unwrap_or(DEFAULT_HEIGHT).to_string();
        let mut command = vec![
            text(&self.client),
            "--resources".into(),
            text(&self.resources),
            "--game-dir".into(),
            text(game_dir),
            "--home".into(),
            text(game_dir),
            "--width".into(),
            width,
            "--height".into(),
            height,
            "--session-stdin".into(),
        ];
        if options.fullscreen {
            command.push("--fullscreen".into());
        }
        command
    }

    /// Whether the resources are complete and current for this build.
    async fn is_prepared(&self) -> Result<bool, AppError> {
        let mut command = tokio::process::Command::new(&self.preparer);
        command.arg("--check").arg("--output").arg(&self.resources);
        #[cfg(windows)]
        command.creation_flags(process::CREATE_NO_WINDOW);
        Ok(command.output().await?.status.success())
    }
}

/// Builds Horizon's resources from the vanilla files, which are installed first.
async fn build_resources(
    context: &Context<'_>,
    account: &Account,
    game: &Game,
    game_dir: &Path,
) -> Result<(), AppError> {
    // Default options, so no custom Java or start command changes what is installed.
    let vanilla = Instance {
        options: Options::default(),
        ..context.instance.clone()
    };
    let job = Job {
        http: context.http,
        paths: context.paths,
        instance: &vanilla,
        client_mod_dir: None,
        progress: context.progress,
    };
    let session = session::create(context.http, context.accounts, account).await?;
    let installed = job.prepare(context.settings, &session).await?;
    // The start command begins with `<java home>/bin/java`.
    let java_home = installed
        .command
        .first()
        .and_then(|java| Path::new(java).parent()?.parent())
        .ok_or_else(|| AppError::Invalid("Java was not found. Try again.".into()))?;

    let (version_json, client_jar, server) = job.horizon_inputs()?;
    let server_jar = client_jar.with_file_name(format!("{}-server.jar", vanilla.mc_version));
    let download = Download {
        url: server.url,
        path: server_jar.clone(),
        sha1: server.sha1,
        size: server.size,
    };
    crate::http::download_all(context.http, vec![download], |_, _| {}).await?;

    let mut command = vec![game.preparer.display().to_string()];
    command.extend(["--prepare".into(), "--complete".into()]);
    for (option, path) in [
        ("--server-jar", server_jar.as_path()),
        ("--version-json", &version_json),
        ("--client-jar", &client_jar),
        ("--libraries-dir", &context.paths.libraries_dir()),
        ("--assets-dir", &context.paths.assets_dir()),
        ("--java-home", java_home),
        ("--output", &game.resources),
    ] {
        command.extend([option.to_string(), path.display().to_string()]);
    }
    (context.progress)("horizon-prepare", 0, 0);
    // Cancelling drops this future, which also ends the preparer.
    let (_keep, mut never) = tokio::sync::oneshot::channel();
    let extras = process::Extras {
        wrapper: None,
        env: &Default::default(),
        secret: "",
        stdin: None,
        kill_on_drop: true,
    };
    let prepared = Prepared {
        command,
        game_dir: game_dir.to_path_buf(),
    };
    let code = process::run(prepared, extras, &mut never, context.on_lines).await?;
    if code != 0 {
        return Err(AppError::Invalid(
            "Horizon could not prepare the game files. See the log, then try again.".into(),
        ));
    }
    Ok(())
}

pub async fn prepare(
    context: &Context<'_>,
    account: &Account,
    build: &Build,
    game_dir: PathBuf,
) -> Result<Start, AppError> {
    let game = Game::new(context.paths, build)?;
    if !game.is_prepared().await? {
        build_resources(context, account, &game, &game_dir).await?;
    }
    let session = session::create(context.http, context.accounts, account).await?;
    let stdin = serde_json::json!({
        "name": session.name,
        "uuid": session.uuid,
        "access_token": session.access_token,
        "user_type": session.user_type,
    });
    Ok(Start {
        prepared: Prepared {
            command: game.client_command(&game_dir, &context.instance.options),
            game_dir,
        },
        env: context.instance.options.env.clone(),
        stdin: Some(stdin.to_string()),
        secret: session.access_token,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_client_gets_the_instance_folder_and_reads_the_session_from_stdin() {
        let game = Game {
            client: "client".into(),
            preparer: "prepare".into(),
            resources: "res".into(),
        };
        let options = Options {
            fullscreen: true,
            ..Options::default()
        };
        let command = game.client_command(Path::new("dir"), &options).join(" ");
        assert_eq!(
            command,
            "client --resources res --game-dir dir --home dir --width 854 --height 480 \
             --session-stdin --fullscreen"
        );
    }
}
