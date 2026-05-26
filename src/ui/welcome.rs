use colored::*;

pub fn show_welcome() {

    println!();

    println!(
        "{}",
        "════════════════════════════════════════"
            .bright_blue()
    );

    println!(
        "{}",
        " REPOFIRST v0.1.0 "
            .black()
            .on_bright_green()
            .bold()
    );

    println!(
        "{}",
        " Understand repositories in seconds"
            .white()
    );

    println!(
        "{}",
        "════════════════════════════════════════"
            .bright_blue()
    );

    println!();

    println!(
        "{}",
        "Quick Start"
            .yellow()
            .bold()
    );

    println!("  repofirst summary .");
    println!("  repofirst stats .");
    println!("  repofirst architecture .");

    println!();

    println!(
        "{}",
        "Commands"
            .yellow()
            .bold()
    );

    println!("  summary       Full repository overview");
    println!("  scan          Show project directories");
    println!("  features      Detect project features");
    println!("  git           Show git information");
    println!("  suggest       Suggest files to read");
    println!("  entrypoints   Show entry files");
    println!("  stats         Show repository statistics");
    println!("  architecture  Guess architecture");
    println!("  version       Show version");

    println!();

    println!(
        "{}",
        "Examples"
            .yellow()
            .bold()
    );

    println!("  repofirst summary .");
    println!("  repofirst architecture ../Idownloader");
    println!("  repofirst stats .");

    println!();

    println!(
        "{}",
        "Use: repofirst --help"
            .cyan()
    );

    println!();
}