use ignore::WalkBuilder;
use std::path::Path;

use crate::models::repo::DirectoryInfo;

pub fn scan_directories(path: &Path) -> Vec<DirectoryInfo> {
    let mut dirs = vec![];

    let walker = WalkBuilder::new(path)
        .hidden(false)
        .ignore(false)
        .git_ignore(false)
        .git_exclude(false)
        .git_global(false)
        .build();

    for entry in walker {
        let entry = match entry {
            Ok(e) => e,
            Err(_) => continue,
        };

        // Only process directories
        if entry
            .file_type()
            .map(|f| f.is_dir())
            .unwrap_or(false)
        {
            let dir_path = entry.path();

            // Skip hidden/system folders
            let folder_name = dir_path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy();

            if folder_name == ".git"
                || folder_name == "target"
                || folder_name == "node_modules"
            {
                continue;
            }

            // Count files inside directory
            let file_count = std::fs::read_dir(dir_path)
                .map(|entries| {
                    entries
                        .filter_map(Result::ok)
                        .filter(|e| e.path().is_file())
                        .count()
                })
                .unwrap_or(0);

            dirs.push(DirectoryInfo {
                name: dir_path.display().to_string(),
                file_count,
            });
        }
    }

    // Sort by file count (largest first)
    dirs.sort_by(|a, b| {
        b.file_count.cmp(&a.file_count)
    });

    dirs
}