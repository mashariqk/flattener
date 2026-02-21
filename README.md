# Folder Flattener

A simple command-line tool that moves all files from nested subdirectories into the specified top-level directory without deleting subdirectories.

## Usage

```
cargo run -- [--dry-run|-n] <directory>
```

- `--dry-run` / `-n`: Preview the moves without changing the filesystem.
- `<directory>`: Path to the directory whose subdirectories should be flattened.
- Files are moved up to the top-level directory. If a filename already exists, a numeric suffix is appended.

Ensure you have Rust installed. Build with `cargo build --release` to create an optimized binary in `target/release/folder_flatten`.

## Notes

- Empty directories are left untouched.
- Symlinks are not followed.
- Errors encountered while moving files are reported but do not stop the process.
