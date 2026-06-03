// An implementation of fortune(6) in Rust.

use std::collections::HashMap;
use std::ffi::OsString;
use std::process;
use std::time::Duration;

use cli::Args;
use fortune::Fortune;

mod cli;
mod fortune;

const MIN_WAIT: u64 = 6;
const CHARS_PER_SEC: usize = 20;
const FORTUNE_DIR: &str = "/usr/share/games/fortunes";

#[derive(Clone, Copy)]
enum LengthMode {
    Short,
    Long,
}

fn print_usage() {
    println!(
        "Usage: fortune [options] [file|dir ...]
  -a, --all              Choose from all lists of maxims
  -c, --show-file        Show the cookie file from which the fortune came
  -e, --equal            Consider all fortune files to be of equal size
  -f, --list-files       Print out the list of files to be searched
  -h, --help             Display usage information and exit
  -i, --ignore-case      Ignore case for -m patterns
  -l, --long             Long dictums only
  -m, --pattern <regex>  Print all fortunes matching the regex
  -n, --short-len <len>  Set the longest length considered short
  -o, --offensive        Choose only from potentially offensive aphorisms
  -s, --short            Short apothegms only
  -w, --wait             Wait before termination"
    );
}

fn main() {
    let mut args = Args::from_env();

    if args.contains(["-h", "--help"]) {
        print_usage();
        return;
    }

    let all = args.contains(["-a", "--all"]);
    let show_file = args.contains(["-c", "--show-file"]);
    let equal = args.contains(["-e", "--equal"]);
    let list_files = args.contains(["-f", "--list-files"]);
    let ignore_case = args.contains(["-i", "--ignore-case"]);
    let offensive = args.contains(["-o", "--offensive"]);
    let wait = args.contains(["-w", "--wait"]);

    let length_mode = args.last_of(&[
        (LengthMode::Short, &["-s", "--short"]),
        (LengthMode::Long, &["-l", "--long"]),
    ]);

    let pattern: Option<String> = args
        .opt_value_from_str(["-m", "--pattern"])
        .unwrap_or_else(|e| {
            eprintln!("fortune: invalid argument for -m: {}", e);
            process::exit(1);
        });

    let short_len: Option<u32> = match args.opt_value_from_str(["-n", "--short-len"]) {
        Ok(Some(v)) => Some(v),
        Ok(None) => None,
        Err(e) => {
            eprintln!("fortune: invalid argument for -n: {}", e);
            process::exit(1);
        }
    };

    let files: Vec<String> = args
        .finish()
        .into_iter()
        .filter_map(|s: OsString| s.into_string().ok())
        .collect();

    let mut filelist = HashMap::new();
    if files.is_empty() {
        filelist.insert(FORTUNE_DIR.to_string(), -1.0);
    } else {
        let mut percentage: f32 = -1.0;
        for m in &files {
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

    if let Err(e) = run(filelist, &RunConfig {
        all,
        show_file,
        equal,
        list_files,
        ignore_case,
        offensive,
        wait,
        length_mode,
        pattern,
        short_len,
    }) {
        eprintln!("Error: {}", e);
        process::exit(1);
    }
}

struct RunConfig {
    all: bool,
    show_file: bool,
    equal: bool,
    list_files: bool,
    ignore_case: bool,
    offensive: bool,
    wait: bool,
    length_mode: Option<LengthMode>,
    pattern: Option<String>,
    short_len: Option<u32>,
}

fn run(list: HashMap<String, f32>, cfg: &RunConfig) -> Result<(), Box<dyn std::error::Error>> {
    let mut fortune = Fortune::new();

    if cfg.offensive {
        fortune = fortune.offensive();
    }

    if cfg.all {
        fortune = fortune.all();
    }

    for (key, val) in list {
        fortune.load(&key, val)?;
    }

    if cfg.equal {
        fortune = fortune.equal_size();
    }

    fortune = fortune.normalize_weights()?;

    if cfg.list_files {
        fortune.print_weights();
        return Ok(());
    }

    if let Some(len) = cfg.short_len {
        fortune = fortune.short_len(len);
    }

    match cfg.length_mode {
        Some(LengthMode::Long) => {
            fortune = fortune.long_only();
        }
        Some(LengthMode::Short) => {
            fortune = fortune.short_only();
        }
        None => {}
    }

    if cfg.show_file {
        fortune = fortune.show_file();
    }

    if let Some(pat) = &cfg.pattern {
        let pattern = if cfg.ignore_case {
            format!("(?i:{pat})")
        } else {
            pat.clone()
        };
        fortune.search(&pattern)?;
    } else {
        let fort_size = fortune.print()?;
        if cfg.wait {
            let wait_time = (fort_size / CHARS_PER_SEC).max(MIN_WAIT as usize);
            std::thread::sleep(Duration::from_secs(wait_time as u64));
        }
    }

    Ok(())
}
