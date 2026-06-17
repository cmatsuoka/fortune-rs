# fortune

A [fortune(6)](https://man7.org/linux/man-pages/man6/fortune.6.html) implementation in Rust.

Print a random quote from a collection of pre-written sayings. Compatible with the
standard fortune cookie file format using `.dat` index files.

## Installation

```bash
cargo install --path .
```

Or build from source:

```bash
cargo build --release
```

The binary will be available at `target/release/fortune`.

## Usage

```
fortune [options] [file|dir ...]
```

Run with no arguments to print a random fortune from the default data directory
(`/usr/share/games/fortunes`):

```bash
fortune
```

Specify custom fortune files or directories:

```bash
fortune /path/to/fortunes
fortune /path/to/file1 /path/to/dir2
```

Control selection probability with percentages:

```bash
fortune 80% funny 20% serious
```

## Options

| Flag              | Description                                          |
|-------------------|------------------------------------------------------|
| `-a`, `--all`         | Choose from all lists, including offensive ones      |
| `-c`, `--show-file`   | Show which file the fortune was selected from        |
| `-e`, `--equal`       | Treat all fortune files as equal size                |
| `-f`, `--list-files`  | List searched files without printing a fortune       |
| `-h`, `--help`        | Display usage information and exit                   |
| `-i`, `--ignore-case` | Ignore case when matching `-m` patterns            |
| `-l`, `--long`        | Long fortunes only                                   |
| `-m`, `--pattern`     | Print all fortunes matching a regex pattern          |
| `-n`, `--short-len`   | Set the maximum character length considered "short"  |
| `-o`, `--offensive`   | Only select from potentially offensive fortunes      |
| `-s`, `--short`       | Short fortunes only                                  |
| `-w`, `--wait`        | Wait before exit based on output length              |

## Dependencies

- [pico-args](https://crates.io/crates/pico-args) — command-line argument parsing
- [byteorder](https://crates.io/crates/byteorder) — binary data reading
- [regex](https://crates.io/crates/regex) — pattern matching for `-m`
- [rand](https://crates.io/crates/rand) — random fortune selection

## License

MIT
