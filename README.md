> [!WARNING]
> Vibed with Claude, not reviewed yet.

# envctl - System-Level Environment Manager

A high-performance, shell-agnostic CLI tool that serves as a single source of truth for environment variables.

## Features

- **Performance**: Sub-millisecond startup (< 5ms)
- **Shell Agnostic**: Export environment to Zsh, Fish, or Nushell
- **Centralized Config**: Single TOML file for all environment variables
- **No Side Effects**: Read-only, outputs to STDOUT
- **Path Management**: Smart path handling with deduplication
- **OS-Specific Logic**: Different configs for macOS vs Linux
- **Variable Interpolation**: Reference config variables using `${VAR}` or system env using `${env.VAR}`
- **Command Substitution**: Set values from command output using `$(command)`

## Installation

1. Clone the repository and build:
```bash
cargo build --release
```

2. Copy the binary to your path:
```bash
sudo cp target/release/envctl /usr/local/bin/
```

## Configuration

Create a config file at `~/.config/envctl/env.toml` (or `$XDG_CONFIG_HOME/envctl/env.toml`):

```toml
[global]
# Basic static values
EDITOR = "nvim"
LANG = "en_US.UTF-8"

# Variable interpolation - reference system environment
XDG_CONFIG_HOME = "$HOME/.config"

# Variable interpolation - reference config variables
RIPGREP_CONFIG_PATH = "${XDG_CONFIG_HOME}/ripgrep/config"

# Command substitution - execute command and use output
LS_COLORS = "$(vivid generate catppuccin-mocha)"

[path]
# Supports variable expansion in paths
prepend = ["$HOME/.local/bin", "$HOME/go/bin"]
append = ["/usr/local/opt/bin"]

[os.macos]
# Command substitution on macOS
JAVA_HOME = "$(/usr/libexec/java_home)"

[os.linux]
# Static path on Linux
JAVA_HOME = "/usr/lib/jvm/default"
```

### Advanced Features

**Variable Interpolation:**
- `$VAR` or `${VAR}` - Reference variables from config or system environment
- `${env.VAR}` - Explicitly reference system environment variable
- Variables are resolved recursively (e.g., `${A}` can reference `${B}`)

**Command Substitution:**
- `$(command)` - Execute shell command and use its output as the value
- Commands are executed with `sh -c`
- STDOUT is captured and trimmed

**Resolution Order:**
1. Static values are loaded from TOML
2. Command substitutions `$(...)` are executed
3. Variable interpolations `${...}` are resolved recursively

## Usage

### Export for your shell

**Zsh** (add to `~/.zshenv`):
```bash
eval "$(envctl export zsh)"
```

**Fish** (add to `~/.config/fish/config.fish`):
```fish
envctl export fish | source
```

**Nushell** (add to `$env.NU_LIB_DIRS`/init.nu):
```nushell
envctl export nu | from json | load-env
```

### Execute with managed environment

```bash
envctl exec python --version
```

### Check configuration

```bash
envctl check
```

## Commands

- `envctl export <shell>` - Generate shell-specific exports
- `envctl exec <command> [args...]` - Run a command with managed environment
- `envctl check` - Validate config and preview environment
