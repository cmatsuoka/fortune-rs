use std::error::Error;
use std::fs::{self, File};
use std::io::{self, BufRead, Read, Seek, SeekFrom};
use std::path;

use byteorder::{BigEndian, ReadBytesExt};
use rand::prelude::*;
use regex::Regex;

const STRFILE_VERSION: u32 = 2;
const STRFILE_FLAG_RANDOM: u32 = 0x1;
const STRFILE_FLAG_ORDERED: u32 = 0x2;
const STRFILE_FLAG_ROTATED: u32 = 0x4;

// String file

#[derive(Clone, Default)]
pub struct Strfile {
    pub name: String,
    pub weight: f32,
    path: path::PathBuf,
    dat: Datfile,
}

impl Strfile {
    pub fn new() -> Self {
        Default::default()
    }

    pub fn load(mut self, path: &path::PathBuf, weight: f32) -> Result<Strfile, Box<dyn Error>> {
        let name = path.file_stem().unwrap().to_str().unwrap().to_string();

        let md = fs::metadata(path)?;
        if !md.is_file() {
            return Err(format!("{}: invalid file type", name).into());
        }

        let mut dat_path = path.clone();
        dat_path.set_extension("dat");

        self.dat.load(&dat_path)?;

        self.name = name;
        self.path = path.clone();
        self.weight = weight;

        Ok(self)
    }

    pub fn num_str(&self) -> usize {
        self.dat.numstr as usize
    }

    pub fn info(&self) -> (usize, usize, usize, u32) {
        let d = &self.dat;
        (d.version as usize, d.longlen as usize, d.shortlen as usize, d.flags)
    }

    pub fn filepath(&self) -> &str {
        self.path.to_str().unwrap()
    }

    pub fn print_one(
        &self,
        slen: u32,
        long_only: bool,
        short_only: bool,
        show_file: bool,
    ) -> Result<usize, Box<dyn Error>> {
        let mut rng = rand::thread_rng();
        let which = rng.gen_range(0..self.dat.numstr) as usize;
        let start = self.dat.start_of(which);
        let size = self.dat.end_of(which) - start - 2;

        if (long_only || size > slen) && (short_only || size <= slen) {
            return Ok(0);
        }

        let file = File::open(&self.path)?;
        let mut f = io::BufReader::new(file);
        f.seek(SeekFrom::Start(start as u64))?;

        let mut s = String::new();
        let sep = self.separator().to_string();
        loop {
            let mut buf = String::new();
            let n = f.read_line(&mut buf)?;
            if n == 0 || buf.trim() == sep {
                break;
            }
            s.push_str(&buf);
        }

        if self.dat.is_rotated() {
            s = rot13(&s);
        }

        if show_file {
            println!("({})\n{}", self.name, self.separator());
        }

        print!("{}", s);

        Ok(s.len())
    }

    pub fn print_matches(
        &self,
        re: &Regex,
        slen: u32,
        long_only: bool,
        short_only: bool,
    ) -> Result<(), Box<dyn Error>> {
        let file = File::open(&self.path)?;
        let mut f = io::BufReader::new(file);
        let mut v = vec![0u8; self.dat.longlen as usize];

        eprintln!("({})\n{}", self.name, self.separator());

        for n in 0..self.dat.numstr as usize {
            let start = self.dat.start_of(n);
            let size = (self.dat.end_of(n) - start) as usize;

            v.resize(size, 0);
            f.seek(SeekFrom::Start(start as u64))?;
            f.read_exact(&mut v[..size])?;

            if (!long_only && size as u32 <= slen) || (!short_only && size as u32 > slen) {
                let s = String::from_utf8_lossy(&v[..size]);
                if re.is_match(&s) {
                    print!("{}", s);
                }
            }
        }

        Ok(())
    }

    fn separator(&self) -> char {
        self.dat.stuff[0] as char
    }
}

// Dat file

#[derive(Default, Clone)]
struct Datfile {
    version: u32,
    numstr: u32,
    longlen: u32,
    shortlen: u32,
    flags: u32,
    stuff: [u8; 4],
    seekpts: Vec<u32>,
}

impl Datfile {
    pub fn load(&mut self, path: &path::PathBuf) -> Result<(), Box<dyn Error>> {
        let file = File::open(path)?;
        let mut f = io::BufReader::new(file);

        self.version = f.read_u32::<BigEndian>()?;

        if self.version > STRFILE_VERSION {
            return Err("invalid data file version".into());
        }

        self.numstr = f.read_u32::<BigEndian>()?;
        self.longlen = f.read_u32::<BigEndian>()?;
        self.shortlen = f.read_u32::<BigEndian>()?;
        self.flags = f.read_u32::<BigEndian>()?;
        f.read_exact(&mut self.stuff)?;

        for _ in 0..(self.numstr + 1) {
            self.seekpts.push(f.read_u32::<BigEndian>()?);
        }

        if self.flags & (STRFILE_FLAG_RANDOM | STRFILE_FLAG_ORDERED) != 0 {
            self.seekpts.sort();
        }

        Ok(())
    }

    #[inline]
    pub fn start_of(&self, which: usize) -> u32 {
        self.seekpts[which]
    }

    #[inline]
    pub fn end_of(&self, which: usize) -> u32 {
        self.seekpts[which + 1]
    }

    #[inline]
    pub fn is_rotated(&self) -> bool {
        self.flags & STRFILE_FLAG_ROTATED != 0
    }
}

/// Apply ROT13 transformation to a string
fn rot13(input: &str) -> String {
    input
        .chars()
        .map(|c| match c {
            'a'..='z' => ((c as u8 - b'a' + 13) % 26) as u8 as char,
            'A'..='Z' => ((c as u8 - b'A' + 13) % 26) as u8 as char,
            _ => c,
        })
        .collect()
}
