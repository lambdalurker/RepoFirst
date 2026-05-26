mod core;
mod git;
mod models;
mod stats;
mod ui;

use clap::{Parser, Subcommand};
use std::path::Path;

use core::architecture::*;
use core::detector::*;
use core::intelligence::*;
use core::language::*;
use core::scanner::*;
use core::suggester::*;

use git::*;

use models::repo::*;

use stats::*;

use ui::formatter::*;
use ui::ui::*;
use ui::welcome::*;

#[derive(Parser)]
#[command(
    name="repofirst",
    version="0.2.0",
    about="Understand unfamiliar repositories quickly"
)]

struct Cli {

    #[command(subcommand)]
    command: Option<Commands>,

    #[arg(short,long)]
    verbose: bool,

    #[arg(short,long)]
    quiet: bool,
}

#[derive(Subcommand)]
enum Commands {

    Summary {

        #[arg(default_value=".")]
        path:String,
    },

    Scan {

        #[arg(default_value=".")]
        path:String,
    },

    Features {

        #[arg(default_value=".")]
        path:String,
    },

    Git {

        #[arg(default_value=".")]
        path:String,
    },

    Suggest {

        #[arg(default_value=".")]
        path:String,
    },

    Entrypoints {

        #[arg(default_value=".")]
        path:String,
    },

    Stats {

        #[arg(default_value=".")]
        path:String,
    },

    Architecture {

        #[arg(default_value=".")]
        path:String,
    },

    Version
}

fn main() {

    let cli = Cli::parse();

    match cli.command {

        None => {

            show_welcome();
        }

        Some(Commands::Summary { path }) => {

            let path =
                Path::new(&path);

            let spinner =
                loading(
                    "Analyzing repository..."
                );

            let architecture =
                detect_architecture(path);

            let stats =
                get_stats(path);

            let repo = RepoInfo {

                language:
                    detect_language(path),

                entry_points:
                    detect_entry_points(path),

                important_files:
                    detect_important_files(path),

                directories:
                    scan_directories(path),

                git:
                    get_git_info(path),

                features:
                    detect_features(path),

                suggested_files:
                    suggest_files(path),

                architecture_kind:
                    architecture.kind,

                architecture_reasons:
                    architecture.reasons,

                stats: SummaryStats {
                    files: stats.files,
                    directories: stats.directories,
                    lines: stats.lines,
                    code_lines: stats.code_lines,
                    largest_directory: stats.largest_directory,
                },

                version:
                    env!("CARGO_PKG_VERSION").to_string(),
            };

            spinner.finish_with_message(
                "Analysis complete"
            );

            print_summary(repo);
        }

        Some(Commands::Scan { path }) => {

            let dirs =
                scan_directories(
                    Path::new(&path)
                );

            println!();

            println!("Directories");
            println!("────────────");

            for dir in dirs
                .iter()
                .take(10)
            {
                println!(
                    "{} ({})",
                    dir.name,
                    dir.file_count
                );
            }
        }

        Some(Commands::Features { path }) => {

            let features =
                detect_features(
                    Path::new(&path)
                );

            println!();

            println!("Features");
            println!("────────");

            for feature
                in features
            {
                println!(
                    "+ {}",
                    feature
                );
            }
        }

        Some(Commands::Git { path }) => {

            match get_git_info(
                Path::new(&path)
            ) {

                Some(info)=>{

                    println!();

                    println!("Git");
                    println!("────");

                    println!(
                        "Branch: {}",
                        info.branch
                    );

                    println!(
                        "Last commit: {}",
                        info.last_commit
                    );

                    println!(
                        "Contributors: {}",
                        info.contributors
                    );
                }

                None=>{

                    println!(
                        "No git repository found"
                    );
                }
            }
        }

        Some(Commands::Suggest { path }) => {

            let files =
                suggest_files(
                    Path::new(&path)
                );

            println!();

            for (i,file)
                in files
                .iter()
                .enumerate()
            {
                println!(
                    "{}. {}",
                    i+1,
                    file
                );
            }
        }

        Some(Commands::Entrypoints { path }) => {

            let entries =
                detect_entry_points(
                    Path::new(&path)
                );

            println!();

            for e in entries {

                println!("{}",e);
            }
        }

        Some(Commands::Stats { path }) => {

            let stats =
                get_stats(
                    Path::new(&path)
                );

            println!();

            println!(
                "Repository Statistics"
            );

            println!(
                "────────────────────"
            );

            println!(
                "Files: {}",
                stats.files
            );

            println!(
                "Directories: {}",
                stats.directories
            );

            println!(
                "Lines: {}",
                stats.lines
            );

            println!(
                "Code Lines: {}",
                stats.code_lines
            );

            println!(
                "Largest Folder: {}",
                stats.largest_directory
            );
        }

        Some(
            Commands::Architecture {
                path
            }
        )=>{

            let arch=
                detect_architecture(
                    Path::new(
                        &path
                    )
                );

            println!();

            println!(
                "Architecture Guess"
            );

            println!(
                "──────────────────"
            );

            println!(
                "\nType:"
            );

            println!(
                "{}",
                arch.kind
            );

            println!(
                "\nReasons:"
            );

            for reason
                in arch.reasons
            {
                println!(
                    "- {}",
                    reason
                );
            }
        }

        Some(
            Commands::Version
        )=>{

            println!(
                "repofirst v0.2.0"
            );
        }
    }
}