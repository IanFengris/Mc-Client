//! Builds the command line. The template keeps `${placeholders}` so the user can edit it safely.

use std::collections::HashMap;

use serde_json::Value;

use super::rules::{allowed, Rule};
use super::version::VersionJson;
use crate::error::AppError;
use crate::instance::options::Options;
use crate::servers;

const QUICK_PLAY: &str = "--quickPlayMultiplayer";

/// Strings are taken as they are, objects only if their rules allow them.
fn flatten(arguments: &[Value]) -> Result<Vec<String>, AppError> {
    let mut result = Vec::new();
    for argument in arguments {
        if let Value::String(text) = argument {
            result.push(text.clone());
            continue;
        }
        let rules: Vec<Rule> = serde_json::from_value(argument["rules"].clone())?;
        if !allowed(&rules) {
            continue;
        }
        match &argument["value"] {
            Value::String(text) => result.push(text.clone()),
            Value::Array(values) => {
                result.extend(values.iter().filter_map(Value::as_str).map(str::to_string))
            }
            _ => {}
        }
    }
    Ok(result)
}

/// The full command, one argument per entry. The first entry is Java itself.
pub fn template(version: &VersionJson, options: &Options) -> Result<Vec<String>, AppError> {
    let mut command: Vec<String> = ["${java}", "-Xms${min_memory}M", "-Xmx${max_memory}M"]
        .map(String::from)
        .to_vec();

    // Mojang's logging setup. For old versions it also closes the Log4Shell hole.
    let logging = version
        .logging
        .as_ref()
        .and_then(|logging| logging["client"]["argument"].as_str());
    if let Some(argument) = logging {
        command.push(argument.replace("${path}", "${log_config}"));
    }
    command.extend(options.jvm_args.iter().cloned());

    let main_class = version
        .main_class
        .clone()
        .ok_or_else(|| AppError::Invalid("The version file names no main class.".into()))?;

    match (&version.minecraft_arguments, &version.arguments) {
        // Before 1.13 the JVM arguments were fixed and only game arguments were listed.
        (Some(game), _) => {
            command.extend(
                [
                    "-Djava.library.path=${natives_directory}",
                    "-cp",
                    "${classpath}",
                ]
                .map(String::from),
            );
            command.push(main_class);
            command.extend(game.split_whitespace().map(String::from));
            command.extend(
                [
                    "--width",
                    "${resolution_width}",
                    "--height",
                    "${resolution_height}",
                ]
                .map(String::from),
            );
        }
        (None, Some(arguments)) => {
            command.extend(flatten(&arguments.jvm)?);
            command.push(main_class);
            command.extend(flatten(&arguments.game)?);
        }
        (None, None) => {
            return Err(AppError::Invalid(
                "The version file has no arguments.".into(),
            ))
        }
    }

    if options.fullscreen {
        command.push("--fullscreen".into());
    }
    command.extend(options.game_args.iter().cloned());
    Ok(command)
}

/// The arguments that make the game connect to `address` once it has started. Versions from 1.20 on
/// list quick play in their version file; older ones take host and port.
pub fn join_server(version: &VersionJson, address: &str) -> Result<Vec<String>, AppError> {
    let parsed = servers::parse_address(address)?;
    let quick_play = version.arguments.as_ref().is_some_and(|arguments| {
        let mut game = arguments.game.iter();
        game.any(|argument| argument.to_string().contains(QUICK_PLAY))
    });
    Ok(if quick_play {
        vec![QUICK_PLAY.into(), address.into()]
    } else {
        vec![
            "--server".into(),
            parsed.host,
            "--port".into(),
            parsed.port.to_string(),
        ]
    })
}

/// Replaces every known `${name}` once. Unknown ones are left as they are.
pub fn substitute(text: &str, values: &HashMap<&str, String>) -> String {
    let mut result = String::new();
    let mut rest = text;
    while let Some(start) = rest.find("${") {
        let Some(length) = rest[start..].find('}') else {
            break;
        };
        let name = &rest[start + 2..start + length];
        result.push_str(&rest[..start]);
        match values.get(name) {
            Some(value) => result.push_str(value),
            None => result.push_str(&rest[start..=start + length]),
        }
        rest = &rest[start + length + 1..];
    }
    result.push_str(rest);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn version(json: &str) -> VersionJson {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn modern_versions_use_their_argument_lists() {
        let modern = version(
            r#"{"mainClass":"Main","arguments":{
                "jvm":["-cp","${classpath}",{"rules":[{"action":"allow","os":{"name":"osx"}}],"value":"-mac"}],
                "game":["--username","${auth_player_name}",
                    {"rules":[{"action":"allow","features":{"is_demo_user":true}}],"value":"--demo"},
                    {"rules":[{"action":"allow","features":{"has_custom_resolution":true}}],"value":["--width","${resolution_width}"]}]}}"#,
        );
        let command = template(&modern, &Options::default()).unwrap();
        assert_eq!(
            command[3..],
            [
                "-cp",
                "${classpath}",
                "Main",
                "--username",
                "${auth_player_name}",
                "--width",
                "${resolution_width}"
            ]
        );
    }

    #[test]
    fn old_versions_get_default_java_arguments_and_user_extras() {
        let old = version(
            r#"{"mainClass":"Main","minecraftArguments":"--username ${auth_player_name}"}"#,
        );
        let options = Options {
            jvm_args: vec!["-Xss2M".into()],
            fullscreen: true,
            ..Options::default()
        };
        let command = template(&old, &options).unwrap();
        assert_eq!(command[3], "-Xss2M");
        assert!(command.contains(&"-Djava.library.path=${natives_directory}".to_string()));
        assert_eq!(command.last().unwrap(), "--fullscreen");
    }

    #[test]
    fn joining_a_server_depends_on_the_version() {
        let new = version(
            r#"{"arguments":{"game":[{"rules":[{"action":"allow",
                "features":{"is_quick_play_multiplayer":true}}],
                "value":["--quickPlayMultiplayer","${quickPlayMultiplayer}"]}]}}"#,
        );
        assert_eq!(
            join_server(&new, "example.com").unwrap(),
            ["--quickPlayMultiplayer", "example.com"]
        );
        let old = version(r#"{"minecraftArguments":"--username x"}"#);
        assert_eq!(
            join_server(&old, "example.com:25570").unwrap(),
            ["--server", "example.com", "--port", "25570"]
        );
        assert!(join_server(&old, "--demo").is_err());
    }

    #[test]
    fn placeholders_are_replaced_once() {
        let values = HashMap::from([("a", "${b}".to_string()), ("b", "x".to_string())]);
        assert_eq!(
            substitute("-D=${a};${b}:${unknown}${", &values),
            "-D=${b};x:${unknown}${"
        );
    }
}
