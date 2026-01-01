use serde_json::{json, Value};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shell {
    Zsh,
    Fish,
    Nushell,
}

impl Shell {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "zsh" => Some(Shell::Zsh),
            "fish" => Some(Shell::Fish),
            "nu" | "nushell" => Some(Shell::Nushell),
            _ => None,
        }
    }
}

/// Generate shell-specific export syntax
pub fn render_exports(env: &HashMap<String, String>, path: &str, shell: Shell) -> String {
    match shell {
        Shell::Zsh => render_zsh(env, path),
        Shell::Fish => render_fish(env, path),
        Shell::Nushell => render_nushell(env, path),
    }
}

fn render_zsh(env: &HashMap<String, String>, path: &str) -> String {
    let mut output = String::new();

    // Export PATH first
    output.push_str(&format!("export PATH=\"{}\"\n", escape_sh(path)));

    // Export other variables
    for (key, value) in env {
        output.push_str(&format!("export {}=\"{}\"\n", key, escape_sh(value)));
    }

    output
}

fn render_fish(env: &HashMap<String, String>, path: &str) -> String {
    let mut output = String::new();

    // Set PATH first
    output.push_str(&format!("set -gx PATH \"{}\"\n", escape_fish(path)));

    // Set other variables
    for (key, value) in env {
        output.push_str(&format!("set -gx {} \"{}\"\n", key, escape_fish(value)));
    }

    output
}

fn render_nushell(env: &HashMap<String, String>, path: &str) -> String {
    let mut env_map = json!({});

    // Add PATH
    if let Value::Object(ref mut obj) = env_map {
        obj.insert("PATH".to_string(), Value::String(path.to_string()));
    }

    // Add other variables
    for (key, value) in env {
        if let Value::Object(ref mut obj) = env_map {
            obj.insert(key.clone(), Value::String(value.clone()));
        }
    }

    // Output as JSON that can be piped to Nushell's `load-env`
    serde_json::to_string(&env_map).unwrap_or_default()
}

/// Escape for shell (basic protection against injection)
fn escape_sh(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('$', "\\$")
        .replace('`', "\\`")
}

/// Escape for Fish shell
fn escape_fish(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shell_from_str() {
        assert_eq!(Shell::from_str("zsh"), Some(Shell::Zsh));
        assert_eq!(Shell::from_str("fish"), Some(Shell::Fish));
        assert_eq!(Shell::from_str("nu"), Some(Shell::Nushell));
        assert_eq!(Shell::from_str("nushell"), Some(Shell::Nushell));
        assert_eq!(Shell::from_str("bash"), None);
    }

    #[test]
    fn test_escape_sh() {
        let input = r#"hello"world$foo`bar"#;
        let output = escape_sh(input);
        assert!(!output.contains("$foo"));
        assert!(!output.contains('`'));
    }
}
