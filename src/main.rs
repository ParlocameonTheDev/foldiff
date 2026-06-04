#![allow(unused)]

use blake3::Hash;
use tokio::{fs, join, task};
use std::{collections::{HashMap, HashSet}, error::Error, path::{Path, PathBuf}};
use sha2::{Sha256, Digest};
use clap::Parser;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let args = Cli::parse();
    let (paths_a, paths_b) = join!(
        get_paths(args.path_a),
        get_paths(args.path_b),
    );

    let paths_a = paths_a?;
    let paths_b = paths_b?;

    let set_a: HashSet<PathBuf> = paths_a.keys().cloned().collect();
    let set_b: HashSet<PathBuf> = paths_b.keys().cloned().collect();

    let intersect = set_a.intersection(&set_b);
    let a_diff_b = set_a.difference(&set_b);
    let b_diff_a = set_b.difference(&set_a);
    
    println!("Files in both:{:#?}", intersect);
    println!("Only in A: {:#?}", a_diff_b);
    println!("Only in B: {:#?}", b_diff_a);

    for (path, hash) in &paths_a {
        if let Some(b_hash) = paths_b.get(path) {
            if hash != b_hash {
                println!("File {path:#?} Checksum Mismatch!");
                println!("File A checksum: {hash}");
                println!("File B checksum: {b_hash}");
            }
        }
    }
    Ok(())
}

async fn get_paths(path: PathBuf) -> Result<(HashMap<PathBuf, Hash>)> {
    let mut set: HashMap<_, _> = HashMap::new();
    let mut dirs = fs::read_dir(&path).await?;

    while let Some(entry) = dirs.next_entry().await? {
        let subpath = entry.path();
        let contents = fs::read(&subpath).await?;
        let hashed = blake3::hash(&contents);
        set.insert(
            subpath.strip_prefix(&path)?.to_path_buf(),
            hashed
        );
    }
    Ok(set)
}


#[derive(Parser, Debug)]
#[command(version, about)]
struct Cli {
    /// Path A
    path_a: PathBuf,
    /// Path B
    path_b: PathBuf,
}
