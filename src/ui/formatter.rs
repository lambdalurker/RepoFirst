use colored::*;

use crate::models::repo::RepoInfo;
pub fn print_summary(repo: RepoInfo) {

    println!();

    println!(
        "{}",
        "════════════════════════════════════"
            .bright_blue()
    );

    println!(
        "{}",
        " REPOFIRST "
            .black()
            .on_bright_green()
            .bold()
    );

    println!(
        "{}",
        "════════════════════════════════════"
            .bright_blue()
    );

    section("Language");

    println!(
        "  {} {}",
        "→".cyan(),
        repo.language.white()
    );

    section("Entry Points");

    if repo.entry_points.is_empty() {
        println!("  {}", "(none detected)".dimmed());
    } else {
        for e in repo.entry_points {
            println!(
                "  {} {}",
                ">".green(),
                e
            );
        }
    }

    section("Important Files");

    if repo.important_files.is_empty() {
        println!("  {}", "(none detected)".dimmed());
    } else {
        for f in repo.important_files {
            println!(
                "  {} {}",
                "-".yellow(),
                f
            );
        }
    }

    section("Directories");

    if repo.directories.is_empty() {
        println!("  {}", "(none detected)".dimmed());
    } else {
        for d in repo
            .directories
            .iter()
            .take(8)
        {
            println!(
                "  {} {} ({})",
                "|".blue(),
                d.name,
                d.file_count
            );
        }
    }

    section("Git");

    if let Some(git) = repo.git {
        println!(
            "  {} Branch: {}",
            "*".green(),
            git.branch
        );

        println!(
            "  {} Last commit: {}",
            "*".yellow(),
            git.last_commit
        );

        println!(
            "  {} Contributors: {}",
            "*".cyan(),
            git.contributors
        );
    } else {
        println!("  {}", "(not a git repo)".dimmed());
    }

    section("Features");

    if repo.features.is_empty() {
        println!("  {}", "(none detected)".dimmed());
    } else {
        for feature in repo.features {
            println!(
                "  {} {}",
                "+".green(),
                feature
            );
        }
    }

    section("Suggested Files");

    if repo.suggested_files.is_empty() {
        println!("  {}", "(none detected)".dimmed());
    } else {
        for (i,file)
            in repo
            .suggested_files
            .iter()
            .enumerate()
        {
            println!(
                "  {}. {}",
                i+1,
                file
            );
        }
    }

    section("Stats");

    println!("  {} Files: {}", "*".blue(), repo.stats.files);
    println!("  {} Directories: {}", "*".blue(), repo.stats.directories);
    println!("  {} Lines: {}", "*".blue(), repo.stats.lines);
    println!("  {} Code Lines: {}", "*".blue(), repo.stats.code_lines);
    println!(
        "  {} Largest Folder: {}",
        "*".blue(),
        repo.stats.largest_directory
    );

    section("Architecture");

    println!(
        "  {} {}",
        "→".cyan(),
        repo.architecture_kind
    );

    if repo.architecture_reasons.is_empty() {
        println!("  {}", "(no reasons detected)".dimmed());
    } else {
        for reason in repo.architecture_reasons {
            println!("  {} {}", "-".yellow(), reason);
        }
    }

    section("Version");
    println!("  {} {}", "#".magenta(), repo.version);

    println!();
}

fn section(title:&str){

    println!();

    println!(
        "{}",
        format!(" {} ", title)
            .bold()
            .black()
            .on_bright_white()
    );
}