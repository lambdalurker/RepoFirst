use ignore::WalkBuilder;
use std::collections::HashMap;
use std::path::Path;

pub fn detect_language(path: &Path) -> String {

    let mut scores: HashMap<String, i32> =
        HashMap::new();

    initialize(&mut scores);

    // File indicators

    add_score(
        &mut scores,
        path.join("Cargo.toml").exists(),
        "Rust",
        10
    );

    add_score(
        &mut scores,
        path.join("package.json").exists(),
        "JavaScript",
        10
    );

    add_score(
        &mut scores,
        path.join("tsconfig.json").exists(),
        "TypeScript",
        8
    );

    add_score(
        &mut scores,
        path.join("next.config.js").exists()
            || path.join("next.config.ts").exists(),
        "Next.js",
        15
    );

    add_score(
        &mut scores,
        path.join("go.mod").exists(),
        "Go",
        10
    );

    add_score(
        &mut scores,
        path.join("pom.xml").exists()
            || path.join("build.gradle").exists()
            || path.join("build.gradle.kts").exists()
            || path.join("settings.gradle").exists()
            || path.join("settings.gradle.kts").exists(),
        "Java",
        10
    );

    add_score(
        &mut scores,
        path.join("requirements.txt").exists()
            || path.join("pyproject.toml").exists(),
        "Python",
        10
    );

    // Extension analysis

    let walker = WalkBuilder::new(path)
        .hidden(false)
        .ignore(false)
        .git_ignore(false)
        .git_exclude(false)
        .git_global(false)
        .build();

    for entry in walker {

        let entry = match entry {
            Ok(v) => v,
            Err(_) => continue
        };

        let p = entry.path();

        if let Some(ext) = p.extension() {

            match ext
                .to_str()
                .unwrap_or("")
            {
                "rs" =>
                    add(&mut scores,"Rust",1),

                "py" =>
                    add(&mut scores,"Python",1),

                "js" =>
                    add(&mut scores,"JavaScript",1),

                "ts" | "tsx" =>
                    add(&mut scores,"TypeScript",1),

                "jsx" =>
                    add(&mut scores,"React",1),

                "go" =>
                    add(&mut scores,"Go",1),

                "java" =>
                    add(&mut scores,"Java",1),

                "cs" =>
                    add(&mut scores,"C#",1),

                "html" =>
                    add(&mut scores,"HTML/CSS",1),

                "css" =>
                    add(&mut scores,"HTML/CSS",1),

                _ => {}
            }
        }
    }

    scores
        .into_iter()
        .max_by_key(
            |(_,score)| *score
        )
        .map(
            |(lang,_)| lang
        )
        .unwrap_or(
            "Unknown".to_string()
        )
}

fn initialize(
    map: &mut HashMap<String,i32>
){

    let languages = [

        "Rust",
        "Python",
        "JavaScript",
        "TypeScript",
        "React",
        "Next.js",
        "Go",
        "Java",
        "C#",
        "HTML/CSS"
    ];

    for lang in languages {

        map.insert(
            lang.to_string(),
            0
        );
    }
}

fn add(
    map: &mut HashMap<String,i32>,
    key: &str,
    score: i32
){

    *map.entry(
        key.to_string()
    )
    .or_insert(0) += score;
}

fn add_score(
    map: &mut HashMap<String,i32>,
    condition: bool,
    key: &str,
    score: i32
){

    if condition {

        add(
            map,
            key,
            score
        );
    }
}