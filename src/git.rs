use std::path::Path;
use std::process::Command;

use crate::models::repo::GitInfo;

pub fn get_git_info(path: &Path) -> Option<GitInfo> {

    let branch = Command::new("git")
        .current_dir(path)
        .args(["branch", "--show-current"])
        .output()
        .ok()?;

    let branch = String::from_utf8_lossy(
        &branch.stdout
    )
    .trim()
    .to_string();

    if branch.is_empty() {
        return None;
    }

    let commit = Command::new("git")
        .current_dir(path)
        .args(["log", "-1", "--pretty=%s"])
        .output()
        .ok()?;

    let last_commit = String::from_utf8_lossy(
        &commit.stdout
    )
    .trim()
    .to_string();

    let contributors = Command::new("git")
        .current_dir(path)
        .args([
            "shortlog",
            "-sn",
            "--all"
        ])
        .output()
        .ok()?;

    let contributors =
        String::from_utf8_lossy(
            &contributors.stdout
        )
        .lines()
        .count();

    Some(GitInfo {
        branch,
        last_commit,
        contributors,
    })
}