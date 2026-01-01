use anyhow::Result;
use clap::{Parser, Subcommand};
use std::process::Command;

mod config;
mod expansion;
mod shell;

use config::EnvConfig;
use shell::{render_exports, Shell};

#[derive(Parser)]
#[command(name = "envctl")]
#[command(about = "System-level environment manager", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Export environment variables for a specific shell
    Export {
        /// Target shell: zsh, fish, or nu
        #[arg(value_parser = parse_shell)]
        shell: Shell,
    },
    /// Execute a command with the managed environment
    Exec {
        /// Command to execute
        command: String,
        /// Arguments to pass to the command
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Check and validate the configuration
    Check,
}

fn parse_shell(s: &str) -> Result<Shell, String> {
    Shell::from_str(s).ok_or_else(|| {
        format!(
            "Invalid shell '{}'. Valid options: zsh, fish, nu",
            s
        )
    })
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Export { shell } => cmd_export(shell)?,
        Commands::Exec { command, args } => cmd_exec(&command, args)?,
        Commands::Check => cmd_check()?,
    }

    Ok(())
}

fn cmd_export(shell: Shell) -> Result<()> {
    let config = EnvConfig::load()?;
    let env = config.compute_env()?;
    let path = config.compute_path(&env)?;
    let output = render_exports(&env, &path, shell);
    print!("{}", output);
    Ok(())
}

fn cmd_exec(command: &str, args: Vec<String>) -> Result<()> {
    let config = EnvConfig::load()?;
    let env = config.compute_env()?;
    let path = config.compute_path(&env)?;

    let mut cmd = Command::new(command);

    // Set environment variables
    cmd.env("PATH", &path);
    for (key, value) in env {
        cmd.env(&key, &value);
    }

    // Append arguments
    for arg in args {
        cmd.arg(arg);
    }

    let status = cmd.status()?;
    std::process::exit(status.code().unwrap_or(1));
}

fn cmd_check() -> Result<()> {
    let config = EnvConfig::load()?;
    let env = config.compute_env()?;
    let path = config.compute_path(&env)?;

    println!("✓ Config file found: {}", EnvConfig::config_path().display());
    println!("\n=== Environment Variables ===");
    for (key, value) in &env {
        println!("{}: {}", key, value);
    }

    println!("\n=== PATH ===");
    for (i, p) in path.split(':').enumerate() {
        println!("[{}] {}", i, p);
    }

    println!("\n✓ Configuration is valid");
    Ok(())
}
