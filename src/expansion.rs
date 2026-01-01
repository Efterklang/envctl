use anyhow::{Context, Result};
use std::collections::HashMap;
use std::process::Command;

/// Expand a value through multiple phases:
/// 1. Command substitution $(...)
/// 2. Variable interpolation ${VAR} and $VAR
pub fn expand_value(
    value: &str,
    config_vars: &HashMap<String, String>,
    max_depth: usize,
) -> Result<String> {
    let mut result = value.to_string();

    // Phase 1: Command substitution
    result = expand_commands(&result)?;

    // Phase 2: Variable interpolation (with recursion protection)
    result = expand_variables(&result, config_vars, max_depth)?;

    Ok(result)
}

/// Expand command substitutions: $(command)
fn expand_commands(value: &str) -> Result<String> {
    let mut result = String::new();
    let mut chars = value.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch == '$' && chars.peek() == Some(&'(') {
            chars.next(); // consume '('

            // Find the matching ')'
            let mut cmd = String::new();
            let mut depth = 1;

            while let Some(c) = chars.next() {
                if c == '(' {
                    depth += 1;
                    cmd.push(c);
                } else if c == ')' {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                    cmd.push(c);
                } else {
                    cmd.push(c);
                }
            }

            // Execute command and capture output
            let output = execute_command(&cmd)
                .with_context(|| format!("Failed to execute command: {}", cmd))?;
            result.push_str(&output);
        } else {
            result.push(ch);
        }
    }

    Ok(result)
}

/// Execute a shell command and return trimmed stdout
fn execute_command(cmd: &str) -> Result<String> {
    let output = Command::new("sh")
        .arg("-c")
        .arg(cmd)
        .output()
        .with_context(|| format!("Failed to spawn shell command: {}", cmd))?;

    if !output.status.success() {
        anyhow::bail!(
            "Command '{}' failed with exit code: {}",
            cmd,
            output.status.code().unwrap_or(-1)
        );
    }

    let stdout =
        String::from_utf8(output.stdout).with_context(|| "Command output is not valid UTF-8")?;

    Ok(stdout.trim().to_string())
}

/// Expand variable references: ${VAR}, ${env.VAR}, $VAR
fn expand_variables(
    value: &str,
    config_vars: &HashMap<String, String>,
    max_depth: usize,
) -> Result<String> {
    if max_depth == 0 {
        anyhow::bail!("Maximum recursion depth reached during variable expansion");
    }

    let mut result = String::new();
    let mut chars = value.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch == '$' {
            if chars.peek() == Some(&'{') {
                // Handle ${VAR} or ${env.VAR}
                chars.next(); // consume '{'
                let var_name = consume_until(&mut chars, '}');

                let expanded = if let Some(env_var) = var_name.strip_prefix("env.") {
                    // ${env.VAR} - explicit system environment
                    std::env::var(env_var).unwrap_or_default()
                } else {
                    // ${VAR} - check config first, then system env
                    config_vars
                        .get(&var_name)
                        .map(|v| {
                            // Recursively expand
                            expand_variables(v, config_vars, max_depth - 1)
                                .unwrap_or_else(|_| v.clone())
                        })
                        .or_else(|| std::env::var(&var_name).ok())
                        .unwrap_or_default()
                };

                result.push_str(&expanded);
            } else if chars
                .peek()
                .map(|c| c.is_alphanumeric() || *c == '_')
                .unwrap_or(false)
            {
                // Handle $VAR (simple form)
                let var_name = consume_var_name(&mut chars);

                let expanded = config_vars
                    .get(&var_name)
                    .map(|v| {
                        expand_variables(v, config_vars, max_depth - 1)
                            .unwrap_or_else(|_| v.clone())
                    })
                    .or_else(|| std::env::var(&var_name).ok())
                    .unwrap_or_else(|| format!("${}", var_name));

                result.push_str(&expanded);
            } else {
                result.push(ch);
            }
        } else {
            result.push(ch);
        }
    }

    Ok(result)
}

/// Consume characters until a delimiter is found
fn consume_until(chars: &mut std::iter::Peekable<std::str::Chars>, delimiter: char) -> String {
    let mut result = String::new();
    while let Some(&c) = chars.peek() {
        if c == delimiter {
            chars.next(); // consume delimiter
            break;
        }
        result.push(c);
        chars.next();
    }
    result
}

/// Consume a valid variable name (alphanumeric + underscore)
fn consume_var_name(chars: &mut std::iter::Peekable<std::str::Chars>) -> String {
    let mut result = String::new();
    while let Some(&c) = chars.peek() {
        if c.is_alphanumeric() || c == '_' {
            result.push(c);
            chars.next();
        } else {
            break;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_expand_commands() {
        let result = expand_commands("hello $(echo world)").unwrap();
        assert_eq!(result, "hello world");
    }

    #[test]
    fn test_expand_variables() {
        let mut vars = HashMap::new();
        vars.insert("FOO".to_string(), "bar".to_string());

        let result = expand_variables("test ${FOO}", &vars, 10).unwrap();
        assert_eq!(result, "test bar");

        let result = expand_variables("test $FOO", &vars, 10).unwrap();
        assert_eq!(result, "test bar");
    }

    #[test]
    fn test_expand_with_system_env() {
        let vars = HashMap::new();
        std::env::set_var("TEST_VAR", "system_value");

        let result = expand_variables("${env.TEST_VAR}", &vars, 10).unwrap();
        assert_eq!(result, "system_value");
    }

    #[test]
    fn test_recursive_expansion() {
        let mut vars = HashMap::new();
        vars.insert("A".to_string(), "hello".to_string());
        vars.insert("B".to_string(), "${A} world".to_string());

        let result = expand_variables("${B}", &vars, 10).unwrap();
        assert_eq!(result, "hello world");
    }
}
