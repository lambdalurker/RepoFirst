use std::fs;
use std::path::Path;

pub fn detect_features(path: &Path) -> Vec<String> {
    let mut features = vec![];

    // Rust projects
    let cargo = path.join("Cargo.toml");

    if cargo.exists() {
        let content = fs::read_to_string(cargo)
            .unwrap_or_default();

        let checks = [
            ("tokio", "Async runtime"),
            ("reqwest", "HTTP client"),
            ("serde", "Serialization"),
            ("clap", "CLI application"),
            ("sqlx", "Database"),
            ("diesel", "Database"),
            ("tracing", "Logging"),
            ("log", "Logging"),
            ("axum", "Web server"),
            ("warp", "Web server"),
            ("actix", "Web server"),
            ("criterion", "Benchmarking"),
        ];

        for (dependency, feature) in checks {
            if content.contains(dependency) {
                features.push(feature.to_string());
            }
        }
    }

    // Generic detection
    if path.join("tests").exists() {
        features.push("Testing".to_string());
    }

    if path.join("Dockerfile").exists() {
        features.push("Containerized".to_string());
    }

    features.sort();
    features.dedup();

    features
}