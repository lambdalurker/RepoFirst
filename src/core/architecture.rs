use std::fs;
use std::path::Path;

#[derive(Debug)]
pub struct Architecture {

    pub kind: String,

    pub reasons: Vec<String>,
}

pub fn detect_architecture(
    path: &Path
)->Architecture {

    let cargo =
        path.join("Cargo.toml");

    if cargo.exists() {

        let content =
            fs::read_to_string(
                cargo
            )
            .unwrap_or_default();

        if content.contains("clap")
        {
            return Architecture {

                kind:
                    "CLI Application"
                    .to_string(),

                reasons: vec![

                    "clap detected"
                    .to_string(),

                    "src/main.rs exists"
                    .to_string()
                ],
            };
        }

        if content.contains("axum")
            || content.contains("warp")
            || content.contains("actix")
        {
            return Architecture {

                kind:
                    "REST API Service"
                    .to_string(),

                reasons: vec![

                    "web framework detected"
                    .to_string()
                ],
            };
        }

        if path
            .join("src/lib.rs")
            .exists()
        {
            return Architecture {

                kind:
                    "Library Crate"
                    .to_string(),

                reasons: vec![
                    "src/lib.rs found"
                    .to_string()
                ],
            };
        }
    }

    Architecture {

        kind:
            "Unknown"
            .to_string(),

        reasons: vec![
            "no pattern matched"
            .to_string()
        ],
    }
}