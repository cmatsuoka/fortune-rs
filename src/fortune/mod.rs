use std::error::Error;
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path;

use rand::prelude::*;
use regex::Regex;

mod strfile;
use strfile::Strfile;

// Fortune reader

pub struct Fortune {
    slen: u32,
    long_only: bool,
    short_only: bool,
    show_file: bool,
    all_forts: bool,
    offend: bool,
    jars: Vec<strfile::Strfile>,
}

type Pathspec = (path::PathBuf, f32);

impl Fortune {
    pub fn new() -> Self {
        Fortune {
            slen: 160,
            long_only: false,
            short_only: false,
            show_file: false,
            all_forts: false,
            offend: false,
            jars: Vec::new(),
        }
    }

    // Load cookie files metadata
    pub fn load(&mut self, what: &str, val: f32) -> Result<(), Box<dyn Error>> {
        let mut files: Vec<Pathspec> = Vec::new();
        let md = fs::metadata(what)?;

        if md.is_dir() {
            files = add_fortune_dir(files, what, val, self.all_forts, self.offend)?;
        } else if md.is_file() {
            files = add_fortune_file(files, what, val)?;
        }

        if files.is_empty() {
            return Err("No fortunes found".into());
        }

        for f in files {
            let sf = Strfile::new();
            self.jars.push(sf.load(&f.0, f.1)?);
        }

        self.jars.sort_by(|a, b| a.name.cmp(&b.name));

        Ok(())
    }

    // Select only long messages
    pub fn long_only(mut self) -> Self {
        self.long_only = true;
        self.short_only = false;
        self
    }

    // Select only short messages
    pub fn short_only(mut self) -> Self {
        self.short_only = true;
        self.long_only = false;
        self
    }

    // Set the short message threshold
    pub fn short_len(mut self, n: u32) -> Self {
        self.slen = n;
        self
    }

    // Set all weights to 1 if considering equal size
    pub fn equal_size(mut self) -> Self {
        for cf in &mut self.jars {
            cf.weight = 1.0;
        }
        self
    }

    // Show the file where the fortune came from
    pub fn show_file(mut self) -> Self {
        self.show_file = true;
        self
    }

    // Allow both offensive and not offensive fortunes
    pub fn all(mut self) -> Self {
        self.all_forts = true;
        self.offend = false;
        self
    }

    // Select only from offensive fortunes
    pub fn offensive(mut self) -> Self {
        self.all_forts = false;
        self.offend = true;
        self
    }

    // Normalize weights to totalize 100%
    pub fn normalize_weights(mut self) -> Result<Self, Box<dyn Error>> {
        let mut total: f32 = 100.0;

        for cf in &self.jars {
            if cf.weight > 0.0 {
                total -= cf.weight;
            }
        }

        if total < 0.0 {
            return Err("percentages must be <= 100".into());
        }

        let mut w: f32 = 0.0;
        for cf in &self.jars {
            if cf.weight < 0.0 {
                w += cf.num_str() as f32;
            }
        }
        for cf in &mut self.jars {
            if cf.weight < 0.0 {
                cf.weight = total * cf.num_str() as f32 / w;
            }
        }

        Ok(self)
    }

    // Choose a random cookie file weighted by its number of strings
    fn pick_jar(&self, rng: &mut impl Rng) -> &strfile::Strfile {
        let weights: Vec<f64> = self.jars.iter().map(|cf| cf.weight as f64 * 100.0).collect();
        let distribution: rand::distributions::WeightedIndex<f64> =
            rand::distributions::WeightedIndex::new(weights).expect("weights cannot be all zero");

        let idx = distribution.sample(rng);
        &self.jars[idx]
    }

    // Get a random string from a random cookie file
    pub fn print(&self) -> Result<usize, Box<dyn Error>> {
        let mut rng = rand::thread_rng();
        loop {
            match self.pick_jar(&mut rng).print_one(self.slen, self.long_only, self.short_only, self.show_file) {
                Ok(val) if val > 0 => return Ok(val),
                Ok(_) => continue,
                Err(e) => return Err(e),
            }
        }
    }

    // Get all strings that match a given regexp pattern
    pub fn search(&self, pat: &str) -> Result<(), Box<dyn Error>> {
        let re = Regex::new(pat)?;

        for cf in &self.jars {
            cf.print_matches(&re, self.slen, self.long_only, self.short_only)?;
        }
        Ok(())
    }

    pub fn print_weights(self) {
        for cf in self.jars {
            let info = cf.info();
            println!(
                " {:6.2}% {:5} {:5} {:5} {}",
                cf.weight,
                cf.num_str(),
                info.1,
                info.2,
                cf.filepath()
            );
        }
    }
}

fn add_fortune_dir(
    mut v: Vec<Pathspec>,
    dir: &str,
    val: f32,
    all_forts: bool,
    offend: bool,
) -> Result<Vec<Pathspec>, io::Error> {
    let mut list: Vec<path::PathBuf> = Vec::new();

    for entry in fs::read_dir(dir)? {
        let mut path = entry?.path();
        if path.extension().and_then(OsStr::to_str) == Some("dat") {
            let stem = path.file_stem().unwrap().to_os_string();
            let name = stem.to_str().unwrap().to_string();

            if all_forts || !(offend ^ name.ends_with("-o")) {
                path.pop();
                path.push(&stem);
                list.push(path);
            }
        }
    }

    let num = list.len() as f32;
    for l in list {
        v.push((l, val / num));
    }

    Ok(v)
}

fn add_fortune_file(
    mut v: Vec<Pathspec>,
    name: &str,
    val: f32,
) -> Result<Vec<Pathspec>, Box<dyn Error>> {
    let datname = String::from(name) + ".dat";
    let md = fs::metadata(&datname)?;

    if md.is_file() {
        v.push((path::PathBuf::from(name), val));
    } else {
        return Err(format!("{}: missing strfile data file", name).into());
    }

    Ok(v)
}
