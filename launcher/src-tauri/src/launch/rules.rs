//! Mojang's `rules`: the last matching rule decides whether an entry is used.

use serde::Deserialize;

/// The name Mojang uses for this operating system.
pub const OS_NAME: &str = if cfg!(windows) { "windows" } else { "linux" };

/// Launcher features that rules can ask for. Everything not listed here is off.
const ENABLED_FEATURES: [&str; 1] = ["has_custom_resolution"];

#[derive(Debug, Clone, Deserialize)]
pub struct Rule {
    action: String,
    os: Option<Os>,
    features: Option<std::collections::HashMap<String, bool>>,
}

#[derive(Debug, Clone, Deserialize)]
struct Os {
    name: Option<String>,
    arch: Option<String>,
    version: Option<String>,
}

impl Rule {
    fn matches(&self) -> bool {
        let os = self.os.as_ref().is_none_or(|os| {
            os.name.as_ref().is_none_or(|name| name == OS_NAME)
                // Only 64-bit systems are supported, so 32-bit rules never match.
                && os.arch.as_deref() != Some("x86")
                // shortcut: OS version rules only add cosmetic flags, so they are never matched.
                && os.version.is_none()
        });
        let features = self
            .features
            .iter()
            .flatten()
            .all(|(name, wanted)| ENABLED_FEATURES.contains(&name.as_str()) == *wanted);
        os && features
    }
}

/// An entry without rules is always allowed.
pub fn allowed(rules: &[Rule]) -> bool {
    if rules.is_empty() {
        return true;
    }
    rules
        .iter()
        .rev()
        .find(|rule| rule.matches())
        .is_some_and(|rule| rule.action == "allow")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(json: &str) -> bool {
        allowed(&serde_json::from_str::<Vec<Rule>>(json).unwrap())
    }

    #[test]
    fn the_last_matching_rule_wins() {
        assert!(check("[]"));
        let all_but_this_os = format!(
            r#"[{{"action":"allow"}},{{"action":"disallow","os":{{"name":"{OS_NAME}"}}}}]"#
        );
        assert!(!check(&all_but_this_os));
        assert!(!check(r#"[{"action":"allow","os":{"name":"osx"}}]"#));
        assert!(check(
            r#"[{"action":"allow"},{"action":"disallow","os":{"name":"osx"}}]"#
        ));
    }

    #[test]
    fn features_and_architecture_are_checked() {
        assert!(check(
            r#"[{"action":"allow","features":{"has_custom_resolution":true}}]"#
        ));
        assert!(!check(
            r#"[{"action":"allow","features":{"is_demo_user":true}}]"#
        ));
        assert!(!check(r#"[{"action":"allow","os":{"arch":"x86"}}]"#));
    }
}
