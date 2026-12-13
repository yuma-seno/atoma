pub mod claude_hooks;
pub mod codex_hooks;
pub mod config;
pub mod credentials;
pub mod hooks;
pub mod llm;
// Crate-internal like `llm::shared`: the grammar is for atoma's own lines, and a
// caller outside that links Rust is a caller that would rather grep the output.
pub(crate) mod machine_line;
pub mod mcp;
pub mod persistence;
pub mod process_protection;
pub mod skill_server;
pub mod template;
pub mod timeouts;

/// Writing a script a test is about to execute.
///
/// A process has one file-descriptor table, so a `fork` on *any* thread inherits a file
/// another test still has open for writing, and `exec` of that file fails with `ETXTBSY`
/// (`Text file busy`) until the inheriting child reaches its own exec. The window is small
/// and it is not zero: with enough tests spawning at once it fails several runs in ten,
/// and it lands on whichever test had the shortest gap between writing its script and
/// running it.
///
/// The descriptor never has to be in this process's table. A child writes the file and
/// exits; a fork here then inherits nothing of it.
#[cfg(test)]
pub(crate) mod test_scripts {
    use std::io::Write;
    use std::path::Path;

    /// Write `body` to `path` and make it executable, from a child process.
    pub(crate) fn write(path: &Path, body: &str) {
        let mut child = std::process::Command::new("/bin/sh")
            .arg("-c")
            .arg("cat > \"$1\" && chmod 755 \"$1\"")
            .arg("sh")
            .arg(path)
            .stdin(std::process::Stdio::piped())
            .spawn()
            .expect("the writer of the script starts");
        child
            .stdin
            .take()
            .expect("stdin is piped")
            .write_all(body.as_bytes())
            .expect("the script reaches the writer");
        let status = child.wait().expect("the writer finishes");
        assert!(
            status.success(),
            "the writer of {} failed: {status}",
            path.display()
        );
    }
}
