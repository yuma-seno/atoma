//! Shared stateless helpers for spawning and isolating external CLI agents.
//!
//! Covers isolated home directories, credential environment stripping, safe
//! in-home state file transfer, UNC prefix normalization, and Windows npm `.cmd`
//! shim unwrapping so `kill_on_drop` kills the real Node process rather than
//! leaving an orphaned child behind `cmd.exe`.

use anyhow::{Context, Result};
use std::collections::{HashMap, HashSet};
use std::path::{Component, Path, PathBuf};
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::process::Command;

/// Ephemeral isolated home directory for one CLI subprocess session.
pub struct IsolatedHome {
    path: PathBuf,
}

impl IsolatedHome {
    /// Create a temporary directory restricted to the current user (`0o700` on Unix).
    pub fn new() -> Result<Self> {
        let mut suffix = [0u8; 12];
        getrandom::fill(&mut suffix).map_err(|e| anyhow::anyhow!("CSPRNG failed: {e}"))?;
        let mut hex = String::with_capacity(suffix.len() * 2);
        for b in suffix {
            use std::fmt::Write;
            let _ = write!(&mut hex, "{b:02x}");
        }
        let path = std::env::temp_dir().join(format!("atoma-cli-{}-{hex}", std::process::id()));
        create_private_dir_all(&path)?;
        Ok(Self { path })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Point `HOME` (and `USERPROFILE` on Windows) at this isolated directory so
    /// the CLI neither reads personal user customizations nor writes into `$HOME`.
    pub fn apply_to_env(&self, env: &mut HashMap<String, String>) {
        let rendered = self.path.to_string_lossy().into_owned();
        env.insert("HOME".to_string(), rendered.clone());
        #[cfg(windows)]
        env.insert("USERPROFILE".to_string(), rendered);
    }
}

impl Drop for IsolatedHome {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

/// Write a file with owner-only permissions (`0o600` on Unix), creating parent directories.
pub fn write_private(path: &Path, contents: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        create_private_dir_all(parent)?;
    }
    std::fs::write(path, contents)
        .with_context(|| format!("Failed to write file {}", path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
            .with_context(|| format!("Failed to set permissions on {}", path.display()))?;
    }
    Ok(())
}

fn create_private_dir_all(dir: &Path) -> Result<()> {
    std::fs::create_dir_all(dir)
        .with_context(|| format!("Failed to create directory {}", dir.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700));
    }
    Ok(())
}

/// Validate that `relative` stays strictly beneath a CLI home root (no leading
/// separator, no `..`, no prefix components).
pub fn inside_home(relative: &str) -> Result<PathBuf> {
    let path = Path::new(relative);
    let mut components = path.components();
    let Some(first) = components.next() else {
        anyhow::bail!("Session state path is empty");
    };
    if !matches!(first, Component::Normal(_))
        || !components.all(|c| matches!(c, Component::Normal(_)))
    {
        anyhow::bail!(
            "Session state path {relative:?} is outside the isolated CLI directory; refusing to write"
        );
    }
    Ok(path.to_path_buf())
}

/// Strip Windows verbatim `\\?\` UNC prefixes returned by `fs::canonicalize`
/// without requiring an external crate, since external Node/CLI tools often reject them.
pub fn strip_unc_prefix(path: &Path) -> PathBuf {
    #[cfg(windows)]
    {
        let raw = path.to_string_lossy();
        if let Some(rest) = raw.strip_prefix(r"\\?\UNC\") {
            return PathBuf::from(format!(r"\\{rest}"));
        }
        if let Some(rest) = raw.strip_prefix(r"\\?\") {
            return PathBuf::from(rest);
        }
    }
    path.to_path_buf()
}

/// Build a sanitized `tokio::process::Command` with all unrelated provider
/// credential environment variables removed and `kill_on_drop(true)` set.
pub fn clean_child_command(
    binary: &str,
    args: &[String],
    allowed_credential_vars: &[&str],
    extra_env: &HashMap<String, String>,
    cwd: &Path,
) -> Result<Command> {
    let resolved = resolve_executable(binary);
    let mut cmd = build_os_command(&resolved, args);

    let keep: HashSet<&str> = allowed_credential_vars.iter().copied().collect();
    for var in crate::infra::credentials::credential_env_names() {
        if !keep.contains(var.as_str()) && !extra_env.contains_key(&var) {
            cmd.env_remove(&var);
        }
    }
    for (k, v) in extra_env {
        cmd.env(k, v);
    }

    cmd.current_dir(strip_unc_prefix(cwd));
    cmd.stdin(Stdio::piped());
    cmd.stdout(Stdio::piped());
    cmd.stderr(Stdio::piped());
    cmd.kill_on_drop(true);
    Ok(cmd)
}

/// Forward every stderr line of a child CLI to `tracing::debug!` and keep a bounded
/// tail in memory for error diagnostics if the CLI exits unexpectedly.
pub fn spawn_stderr_drainer<R: AsyncRead + Unpin + Send + 'static>(
    stderr: R,
    provider: &'static str,
) -> tokio::task::JoinHandle<String> {
    tokio::spawn(async move {
        let mut reader = BufReader::new(stderr);
        let mut line = String::new();
        let mut tail: Vec<String> = Vec::new();
        loop {
            line.clear();
            match reader.read_line(&mut line).await {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    let trimmed = line.trim_end().to_string();
                    if !trimmed.is_empty() {
                        tracing::debug!(provider, "[ACP stderr] {}", trimmed);
                        if tail.len() >= 40 {
                            tail.remove(0);
                        }
                        tail.push(trimmed);
                    }
                }
            }
        }
        tail.join("\n")
    })
}

fn resolve_executable(binary: &str) -> PathBuf {
    let raw = Path::new(binary);
    if raw.components().count() > 1 {
        return raw.to_path_buf();
    }
    let Some(path_var) = std::env::var_os("PATH") else {
        return raw.to_path_buf();
    };
    for dir in std::env::split_paths(&path_var) {
        if let Some(found) = resolve_in_dir(&dir, binary) {
            return found;
        }
    }
    raw.to_path_buf()
}

fn resolve_in_dir(dir: &Path, binary: &str) -> Option<PathBuf> {
    #[cfg(windows)]
    {
        // Skip extensionless POSIX shell shims that `npm install -g` places alongside
        // `.cmd` / `.exe` wrappers; only probe explicit PATHEXT extensions unless
        // the caller already included an extension.
        if Path::new(binary).extension().is_some() {
            let candidate = dir.join(binary);
            if candidate.is_file() {
                return Some(candidate);
            }
        } else {
            for ext in [".exe", ".cmd", ".bat", ".com"] {
                let candidate = dir.join(format!("{binary}{ext}"));
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
        None
    }
    #[cfg(not(windows))]
    {
        let candidate = dir.join(binary);
        candidate.is_file().then_some(candidate)
    }
}

fn build_os_command(program: &Path, args: &[String]) -> Command {
    #[cfg(windows)]
    {
        let ext = program
            .extension()
            .and_then(|e| e.to_str())
            .map(str::to_ascii_lowercase);
        if matches!(ext.as_deref(), Some("cmd") | Some("bat")) {
            if let Some((node, script)) = parse_npm_cmd_shim(program) {
                let mut cmd = Command::new(node);
                cmd.arg(script);
                cmd.args(args);
                return cmd;
            }
            let comspec = std::env::var_os("ComSpec").unwrap_or_else(|| "cmd.exe".into());
            let mut cmd = Command::new(comspec);
            cmd.args(["/D", "/S", "/C"]);
            cmd.arg(program);
            cmd.args(args);
            return cmd;
        }
    }
    let mut cmd = Command::new(program);
    cmd.args(args);
    cmd
}

/// Unwrap standard npm `.cmd` shims (`"%_prog%" "%dp0%\node_modules\...\index.js" %*`)
/// into `(node_executable, script_path)` so `kill_on_drop` terminates `node` directly.
#[cfg(windows)]
fn parse_npm_cmd_shim(shim: &Path) -> Option<(PathBuf, PathBuf)> {
    let dir = shim.parent()?;
    let contents = std::fs::read_to_string(shim).ok()?;
    let marker = "%dp0%\\";
    let start = contents.find(marker)? + marker.len();
    let rest = &contents[start..];
    let end = rest.find(['"', '\r', '\n'])?;
    let rel = rest[..end].trim();
    if rel.is_empty() {
        return None;
    }
    let script = dir.join(rel);
    if !script.is_file() {
        return None;
    }
    let local_node = dir.join("node.exe");
    let node = if local_node.is_file() {
        local_node
    } else {
        PathBuf::from("node")
    };
    Some((node, script))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inside_home_rejects_traversal_and_absolute_paths() {
        assert!(inside_home("").is_err());
        assert!(inside_home("/etc/passwd").is_err());
        assert!(inside_home("../secret").is_err());
        assert!(inside_home("sessions/../../etc/passwd").is_err());
        assert!(inside_home("./relative").is_err());
        assert_eq!(
            inside_home("sessions/2026/thread.jsonl").unwrap(),
            PathBuf::from("sessions/2026/thread.jsonl")
        );
    }

    #[test]
    fn clean_child_command_strips_unlisted_credentials() {
        let dir = tempfile::tempdir().unwrap();
        let mut extra = HashMap::new();
        extra.insert("CUSTOM_VAR".to_string(), "1".to_string());
        let cmd = clean_child_command(
            "agy",
            &["acp".into()],
            &["CODEX_API_KEY"],
            &extra,
            dir.path(),
        )
        .unwrap();
        let envs: HashMap<String, Option<String>> = cmd
            .as_std()
            .get_envs()
            .map(|(k, v)| {
                (
                    k.to_string_lossy().into_owned(),
                    v.map(|val| val.to_string_lossy().into_owned()),
                )
            })
            .collect();
        assert_eq!(envs.get("CUSTOM_VAR"), Some(&Some("1".to_string())));
        assert_eq!(envs.get("ANTHROPIC_API_KEY"), Some(&None));
        assert_eq!(envs.get("OPENAI_API_KEY"), Some(&None));
        assert!(!envs.get("CODEX_API_KEY").is_some_and(Option::is_none));
    }

    #[cfg(windows)]
    #[test]
    fn isolated_home_sets_both_home_and_userprofile_on_windows() {
        let home = IsolatedHome::new().unwrap();
        let mut env = HashMap::new();
        home.apply_to_env(&mut env);
        let expected = home.path().to_string_lossy().into_owned();
        assert_eq!(env.get("HOME"), Some(&expected));
        assert_eq!(env.get("USERPROFILE"), Some(&expected));
    }

    #[cfg(windows)]
    #[test]
    fn resolve_in_dir_prefers_windows_extensions_over_extensionless_npm_shim() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("claude-agent-acp"), "#!/bin/sh\n").unwrap();
        std::fs::write(
            dir.path().join("claude-agent-acp.cmd"),
            "@ECHO off\r\n\"node\" \"%dp0%\\node_modules\\pkg\\index.js\" %*\r\n",
        )
        .unwrap();
        let found = resolve_in_dir(dir.path(), "claude-agent-acp").unwrap();
        assert_eq!(found, dir.path().join("claude-agent-acp.cmd"));
    }

    #[cfg(windows)]
    #[test]
    fn strip_unc_prefix_handles_local_and_unc_paths() {
        assert_eq!(
            strip_unc_prefix(Path::new(r"\\?\C:\repos\atoma")),
            PathBuf::from(r"C:\repos\atoma")
        );
        assert_eq!(
            strip_unc_prefix(Path::new(r"\\?\UNC\server\share\dir")),
            PathBuf::from(r"\\server\share\dir")
        );
    }
}
