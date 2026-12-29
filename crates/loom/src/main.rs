//! Loom, the level editor. With a window for people, and commands for agents,
//! scripts and people who prefer typing. Both make the same edits.

mod cli;
mod passages;
mod picture;
mod report;
mod window;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = match words[..] {
        [] | ["edit"] => window::open(None),
        ["edit", path] => window::open(Some(path)),
        _ => cli::run(&words),
    };
    if let Err(e) = done {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}
