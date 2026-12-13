use std::{env, path::Path, process::Command};

fn main() {
    for input in [
        "build.rs",
        "src",
        "Cargo.toml",
        "Cargo.lock",
        "../src",
        "../Cargo.toml",
        "../Cargo.lock",
        "../crates/editor-model/src",
        "../crates/editor-model/Cargo.toml",
        "../rust-toolchain.toml",
    ] {
        println!("cargo:rerun-if-changed={input}");
    }

    let commit = source_commit();
    let status = commit
        .as_ref()
        .and_then(|_| git(&["status", "--porcelain", "--untracked-files=normal"]));
    let dirty = match status {
        Some(changes) if changes.is_empty() => "false",
        Some(_) => "true",
        None => "unknown",
    };
    let commit = commit.as_deref().unwrap_or("unknown");
    println!("cargo:rustc-env=BDRPG_COMMIT={commit}");
    println!("cargo:rustc-env=BDRPG_DIRTY={dirty}");
}

fn source_commit() -> Option<String> {
    if !watch_git("HEAD") {
        return None;
    }
    watch_git("index");
    if let Some(branch) = git(&["symbolic-ref", "--quiet", "HEAD"]) {
        if !watch_git(&branch) {
            // A packed branch gets a new loose ref on the next commit.
            watch_git("packed-refs");
            watch_git("refs/heads");
        }
    }
    git(&["rev-parse", "--verify", "HEAD^{commit}"])
}

fn watch_git(name: &str) -> bool {
    // In a linked worktree HEAD and the branch ref live in different directories.
    let Some(path) = git(&["rev-parse", "--path-format=absolute", "--git-path", name]) else {
        return false;
    };
    if path.contains(['\n', '\r']) || !Path::new(&path).exists() {
        return false;
    }
    println!("cargo:rerun-if-changed={path}");
    true
}

fn git(args: &[&str]) -> Option<String> {
    let manifest = env::var_os("CARGO_MANIFEST_DIR")?;
    let output = Command::new("git")
        .current_dir(Path::new(&manifest).parent()?)
        // Never discover the enclosing repository of an unpacked source archive.
        .args(["--git-dir=.git", "--work-tree=."])
        .args(args)
        .env_remove("GIT_COMMON_DIR")
        .env_remove("GIT_INDEX_FILE")
        .env("GIT_OPTIONAL_LOCKS", "0")
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim_end().into())
}
