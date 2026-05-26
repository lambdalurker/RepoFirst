use std::path::Path;

pub fn suggest_files(path: &Path) -> Vec<String> {
    let mut files = vec![];

    let priority = [
        "README.md",
        "Cargo.toml",
        "package.json",
        "src/main.rs",
        "src/lib.rs",
        "main.py",
        "app.py",
        ".env.example",
        "Dockerfile",
    ];

    for file in priority {
        if path.join(file).exists() {
            files.push(file.to_string());
        }
    }

    files
}