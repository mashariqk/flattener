use std::collections::HashSet;
use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

fn main() -> io::Result<()> {
    let mut args = env::args().skip(1);
    let mut dry_run = false;
    let mut directory: Option<PathBuf> = None;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--dry-run" | "-n" => {
                dry_run = true;
            }
            _ if directory.is_none() => {
                directory = Some(PathBuf::from(arg));
            }
            _ => {
                eprintln!("Unexpected argument '{arg}'.");
                print_usage_and_exit();
            }
        }
    }

    let dir = directory.unwrap_or_else(|| {
        eprintln!("Missing directory argument.");
        print_usage_and_exit();
    });

    if !dir.is_dir() {
        eprintln!("Error: '{}' is not a directory", dir.display());
        std::process::exit(1);
    }

    let mut moved_files = 0usize;
    let mut planned_destinations = HashSet::new();

    for entry in walkdir::WalkDir::new(&dir)
        .min_depth(1)
        .follow_links(false)
        .into_iter()
        .filter_map(|e| match e {
            Ok(e) => Some(e),
            Err(err) => {
                eprintln!("Skipping entry: {err}");
                None
            }
        })
    {
        let path = entry.into_path();
        if path.is_dir() {
            continue;
        }

        let file_name = match path.file_name() {
            Some(name) => name,
            None => continue,
        };

        let mut destination = dir.join(file_name);

        if destination.exists() || planned_destinations.contains(&destination) {
            destination = find_unique_name(&dir, file_name, &planned_destinations);
        }

        if dry_run {
            println!(
                "Would move '{}' to '{}'",
                path.display(),
                destination.display()
            );
            planned_destinations.insert(destination);
            moved_files += 1;
            continue;
        }

        match fs::rename(&path, &destination) {
            Ok(_) => {
                planned_destinations.insert(destination);
                moved_files += 1;
            }
            Err(err) => {
                eprintln!("Failed to move '{}': {err}", path.display());
            }
        }
    }

    if dry_run {
        println!(
            "Dry run complete: would move {moved_files} files into '{}'.",
            dir.display()
        );
    } else {
        println!("Moved {moved_files} files into '{}'.", dir.display());
    }

    Ok(())
}

fn find_unique_name(
    dir: &Path,
    original_name: &std::ffi::OsStr,
    reserved: &HashSet<PathBuf>,
) -> PathBuf {
    let mut count = 1;
    loop {
        let candidate = match original_name.to_str() {
            Some(name) => {
                let (stem, ext) = split_name(name);
                let new_name = match &ext {
                    Some(ext) if !ext.is_empty() => format!("{stem}_{count}.{ext}"),
                    _ => format!("{stem}_{count}"),
                };
                dir.join(new_name)
            }
            None => dir.join(format!("file_{count}")),
        };

        if !candidate.exists() && !reserved.contains(&candidate) {
            return candidate;
        }
        count += 1;
    }
}

fn split_name(name: &str) -> (String, Option<String>) {
    match name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() => (stem.to_owned(), Some(ext.to_owned())),
        _ => (name.to_owned(), None),
    }
}

fn print_usage_and_exit() -> ! {
    eprintln!("Usage: flattener [--dry-run|-n] <directory>");
    std::process::exit(1);
}
