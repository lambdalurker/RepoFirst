use ignore::WalkBuilder;
use std::path::Path;

pub fn detect_entry_points(
    path: &Path,
) -> Vec<String> {

    let mut entries = vec![];

    let candidates = [

        // Rust
        "src/main.rs",
        "src/lib.rs",

        // Python
        "main.py",
        "app.py",

        // Node
        "index.js",
        "server.js",
        "app.js",

        // React/Vite
        "src/main.js",
        "src/main.ts",
        "src/App.jsx",
        "src/App.tsx",

        // Next.js
        "pages/index.js",
        "pages/index.tsx",

        // Web
        "index.html",

        // Java
        "src/Main.java",

        // Go
        "main.go",
    ];

    for candidate in candidates {

        if path
            .join(candidate)
            .exists()
        {
            entries.push(
                candidate.to_string()
            );
        }
    }

    // Java (scan for main methods and common app entrypoints)
    let java_root = path.join("src").join("main").join("java");
    if java_root.exists() {
        let walker = WalkBuilder::new(&java_root)
            .hidden(false)
            .ignore(false)
            .git_ignore(false)
            .git_exclude(false)
            .git_global(false)
            .build();

        for entry in walker {
            let entry = match entry {
                Ok(v) => v,
                Err(_) => continue,
            };

            let p = entry.path();

            if p.is_file() && p.extension().and_then(|v| v.to_str()) == Some("java") {
                let file_name = p.file_name().and_then(|v| v.to_str()).unwrap_or("");

                if file_name == "Main.java"
                    || file_name.ends_with("Application.java")
                    || file_name.ends_with("App.java")
                {
                    if let Ok(rel) = p.strip_prefix(path) {
                        entries.push(rel.display().to_string());
                        continue;
                    }
                }

                if let Ok(content) = std::fs::read_to_string(p) {
                    if content.contains("public static void main") {
                        if let Ok(rel) = p.strip_prefix(path) {
                            entries.push(rel.display().to_string());
                        }
                    }
                }
            }
        }
    }

    entries.sort();
    entries.dedup();

    entries
}

pub fn detect_important_files(
    path: &Path,
) -> Vec<String> {

    let mut files = vec![];

    let important = [

        // Documentation
        "README.md",
        "LICENSE",
        "CHANGELOG.md",
        "CONTRIBUTING.md",

        // Git
        ".gitignore",
        ".gitattributes",

        // Rust
        "Cargo.toml",
        "rust-toolchain.toml",

        // Java
        "pom.xml",
        "build.gradle",
        "build.gradle.kts",
        "settings.gradle",
        "settings.gradle.kts",
        "gradle.properties",
        "mvnw",
        "gradlew",

        // JS ecosystem
        "package.json",
        "package-lock.json",
        "yarn.lock",
        "pnpm-lock.yaml",
        "tsconfig.json",

        // Containers
        "Dockerfile",
        "docker-compose.yml",

        // Environment
        ".env",
        ".env.example",

        // Build
        "Makefile",

        // CI/CD
        ".github/workflows",

        // Framework configs
        "vite.config.js",
        "vite.config.ts",

        "next.config.js",
        "next.config.ts",

        "webpack.config.js",

        "tailwind.config.js",
        "tailwind.config.ts",
    ];

    for file in important {

        if path.join(file).exists() {

            files.push(
                file.to_string()
            );
        }
    }

    files
}