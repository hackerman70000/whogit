use clap::Parser;
use whogit::cli::{Cli, BANNER};
use whogit::extractor::extract_from_git_log;
use whogit::git::resolve_repo;
use whogit::output::{format_text, generate_json_filename, print_summary, save_json};

fn main() {
    let cli = Cli::parse();

    println!("{BANNER}");

    let result = resolve_repo(&cli.repo).and_then(|r| {
        extract_from_git_log(&r.path, false, cli.show_noreply).and_then(|map| {
            print_summary(&map);

            if cli.format == "json" {
                let filename = generate_json_filename(&cli.repo);
                save_json(&map, &filename)
            } else {
                println!("{}", format_text(&map));
                Ok(())
            }
        })
    });

    if let Err(e) = result {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}
