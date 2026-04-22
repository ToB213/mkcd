use anyhow::{bail, Context, Result};
use clap::{CommandFactory, Parser, ValueEnum};
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

#[derive(Parser)]
#[command(
    name = "mkcd-bin",
    version,
    about = "Create a directory and print its absolute path for shell cd integration"
)]
struct Cli {
    /// Directory to create
    dir: Option<std::path::PathBuf>,

    /// Output shell function definition for the given shell
    #[arg(long, value_name = "SHELL")]
    init: Option<Shell>,

    /// Create parent directories as needed (default: enabled)
    #[arg(short = 'p', long)]
    parents: bool,

    /// Set directory permissions in octal (e.g. 755)
    #[arg(short = 'm', long, value_name = "MODE")]
    mode: Option<String>,
}

#[derive(Clone, ValueEnum)]
enum Shell {
    Bash,
    Zsh,
    Fish,
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();

    if let Some(shell) = cli.init {
        print_shell_init(shell);
        return Ok(());
    }

    let Some(dir) = cli.dir else {
        Cli::command().print_help()?;
        eprintln!();
        std::process::exit(1);
    };

    let mode = cli.mode.as_deref().map(parse_mode).transpose()?;

    create_dir(&dir, mode)?;

    let abs = fs::canonicalize(&dir)
        .with_context(|| format!("failed to resolve path: {}", dir.display()))?;

    println!("{}", abs.display());

    Ok(())
}

fn print_shell_init(shell: Shell) {
    match shell {
        Shell::Bash => print!(
            r#"mkcd() {{
  local dir
  dir=$(mkcd-bin "$@") || return $?
  builtin cd "$dir" || return $?
  command -v zoxide > /dev/null 2>&1 && zoxide add "$dir"
  return 0
}}
"#
        ),
        Shell::Zsh => print!(
            r#"mkcd() {{
  local dir
  dir=$(mkcd-bin "$@") || return $?
  builtin cd "$dir" || return $?
  command -v zoxide > /dev/null 2>&1 && zoxide add "$dir"
  return 0
}}
"#
        ),
        Shell::Fish => print!(
            r#"function mkcd
  set -l dir (mkcd-bin $argv); or return $status
  builtin cd $dir; or return $status
  if command -q zoxide
    zoxide add $dir
  end
end
"#
        ),
    }
}

fn parse_mode(mode: &str) -> Result<u32> {
    u32::from_str_radix(mode, 8).with_context(|| format!("Invalid mode: {mode}"))
}

fn create_dir(path: &Path, mode: Option<u32>) -> Result<()> {
    let result = {
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            let mut builder = fs::DirBuilder::new();
            builder.recursive(true);
            if let Some(m) = mode {
                builder.mode(m);
            }
            builder.create(path)
        }
        #[cfg(not(unix))]
        {
            let _ = mode;
            let mut builder = fs::DirBuilder::new();
            builder.recursive(true);
            builder.create(path)
        }
    };

    match result {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == ErrorKind::AlreadyExists => {
            bail!("Not a directory: {}", path.display())
        }
        Err(e) if e.kind() == ErrorKind::PermissionDenied => {
            bail!("Permission denied: {}", path.display())
        }
        Err(e) => Err(e).with_context(|| format!("failed to create directory: {}", path.display())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_mode_valid() {
        assert_eq!(parse_mode("755").unwrap(), 0o755);
        assert_eq!(parse_mode("644").unwrap(), 0o644);
        assert_eq!(parse_mode("700").unwrap(), 0o700);
    }

    #[test]
    fn parse_mode_invalid() {
        assert!(parse_mode("999").is_err());
        assert!(parse_mode("abc").is_err());
        assert!(parse_mode("").is_err());
    }

    #[test]
    fn create_dir_creates_nested() {
        let tmp = std::env::temp_dir().join(format!("mkcd-nested-{}", std::process::id()));
        let nested = tmp.join("a/b/c");
        create_dir(&nested, None).unwrap();
        assert!(nested.is_dir());
        fs::remove_dir_all(&tmp).unwrap();
    }

    #[test]
    fn create_dir_existing_is_ok() {
        let tmp = std::env::temp_dir().join(format!("mkcd-existing-{}", std::process::id()));
        fs::create_dir_all(&tmp).unwrap();
        assert!(create_dir(&tmp, None).is_ok());
        fs::remove_dir_all(&tmp).unwrap();
    }

    #[test]
    fn create_dir_file_exists_errors() {
        let tmp = std::env::temp_dir().join(format!("mkcd-file-{}", std::process::id()));
        fs::write(&tmp, b"").unwrap();
        let err = create_dir(&tmp, None).unwrap_err();
        assert!(err.to_string().contains("Not a directory"));
        fs::remove_file(&tmp).unwrap();
    }
}
