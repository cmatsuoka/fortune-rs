// An implementation of fortune(6) in Rust.

use std::collections::HashMap;
use std::process;
use std::time::Duration;

use clap::Parser;
use fortune::Fortune;

mod fortune;

const MIN_WAIT: u64 = 6;
const CHARS_PER_SEC: usize = 20;
const FORTUNE_DIR: &str = "/usr/share/games/fortunes";

#[derive(Parser)]
#[command(name = "fortune")]
#[command(about = "Print a random fortune")]
#[command(args_override_self = true)]
struct Cli {
    /// Choose from all lists of maxims
    #[arg(short = 'a', long)]
    all: bool,

    /// Show the cookie file from which the fortune came
    #[arg(short = 'c', long)]
    show_file: bool,

    /// Consider all fortune files to be of equal size
    #[arg(short = 'e', long)]
    equal: bool,

    /// Print out the list of files to be searched
    #[arg(short = 'f', long)]
    list_files: bool,

    /// Long dictums only
    #[arg(short = 'l', long)]
    long: bool,

    /// Print all fortunes matching the regex
    #[arg(short = 'm', long)]
    pattern: Option<String>,

    /// Set the longest length considered short
    #[arg(short = 'n', long, value_name = "len")]
    short_len: Option<u32>,

    /// Choose only from potentially offensive aphorisms
    #[arg(short = 'o', long)]
    offensive: bool,

    /// Short apothegms only
    #[arg(short = 's', long)]
    short: bool,

    /// Ignore case for -m patterns
    #[arg(short = 'i', long)]
    ignore_case: bool,

    /// Wait before termination
    #[arg(short = 'w', long)]
    wait: bool,

    /// File or directory paths with optional percentages (e.g., "file 50%")
    files: Vec<String>,
}

fn main() {
    let cli = Cli::parse();

    let mut filelist = HashMap::new();
    if cli.files.is_empty() {
        filelist.insert(FORTUNE_DIR.to_string(), -1.0);
    } else {
        let mut percentage: f32 = -1.0;
        for m in &cli.files {
            if m.ends_with('%') {
                let num = &m[..m.len() - 1];
                percentage = num.parse::<f32>().unwrap_or_else(|_| {
                    eprintln!("Invalid percentage: {}", m);
                    process::exit(1);
                });
            } else {
                filelist.insert(m.clone(), percentage);
                percentage = -1.0;
            }
        }
    }

    if let Err(e) = run(filelist, &cli) {
        eprintln!("Error: {}", e);
        process::exit(1);
    }
}

fn run(list: HashMap<String, f32>, cli: &Cli) -> Result<(), Box<dyn std::error::Error>> {
    let mut fortune = Fortune::new();

    if cli.offensive {
        fortune = fortune.offensive();
    }

    if cli.all {
        fortune = fortune.all();
    }

    for (key, val) in list {
        fortune.load(&key, val)?;
    }

    if cli.equal {
        fortune = fortune.equal_size();
    }

    fortune = fortune.normalize_weights()?;

    if cli.list_files {
        fortune.print_weights();
        return Ok(());
    }

    if let Some(len) = cli.short_len {
        fortune = fortune.short_len(len);
    }

    if cli.long {
        fortune = fortune.long_only();
    }

    if cli.short {
        fortune = fortune.short_only();
    }

    if cli.show_file {
        fortune = fortune.show_file();
    }

    if let Some(pat) = &cli.pattern {
        let pattern = if cli.ignore_case {
            format!("(?i:{pat})")
        } else {
            pat.clone()
        };
        fortune.search(&pattern)?;
    } else {
        let fort_size = fortune.print()?;
        if cli.wait {
            let wait_time = (fort_size / CHARS_PER_SEC).max(MIN_WAIT as usize);
            std::thread::sleep(Duration::from_secs(wait_time as u64));
        }
    }

    Ok(())
}
