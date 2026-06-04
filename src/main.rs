#![allow(unused)]

use blake3::Hash;
use tokio::{fs, join, task};
use std::{collections::{HashMap, HashSet}, error::Error, path::{self, Path, PathBuf}};
use sha2::{Sha256, Digest};
use clap::Parser;
use colored::Colorize;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[tokio::main()]
async fn main() -> Result<()> {
    let args = Cli::parse();
    
    let (paths_a, paths_b) = join!(
        get_paths(&args.path_a),
        get_paths(&args.path_b),
    );

    let paths_a = paths_a?;
    let paths_b = paths_b?;


    let set_a: HashSet<PathBuf> = paths_a.keys().cloned().collect();
    let set_b: HashSet<PathBuf> = paths_b.keys().cloned().collect();

    let intersect = set_a.intersection(&set_b);
    let a_diff_b = set_a.difference(&set_b);
    let b_diff_a = set_b.difference(&set_a);
    
    println!("Files in both:{:#?}", intersect);
    println!("{}", "Files only in A: ".cyan());
    a_diff_b.for_each(|file| println!("{}", file.display().to_string().green()));
    println!("{}", "Files only in B: ".cyan());
    b_diff_a.for_each(|file| println!("{}", file.display().to_string().green()));

    let mut checksum_fail: bool = false;

    for (path, a_hash) in &paths_a {
        if let Some(b_hash) = paths_b.get(path) {
            if a_hash != b_hash {
                println!("{} {path:#?} {}", "File".bright_red(), "Checksum Mismatch!".bright_red());
                println!("{}{}", "File A checksum: ".bright_red(), a_hash.to_string().bright_red());
                println!("{}{}", "File B checksum: ".bright_red(), b_hash.to_string().bright_red());
                checksum_fail = true;
            }
        }
    }
    if(checksum_fail) { println!("{}", "\nSome checksums failed to verify. Should these files match?".bright_red()) }
    Ok(())
}

async fn get_paths(root_path: &Path) -> Result<HashMap<PathBuf, blake3::Hash>> {
    let mut set: HashMap<_, _> = HashMap::new();


    // Allows for for recursive directory scanning without actual recursive async
    let mut dir_stack = vec![root_path.to_path_buf()];

   
    while let Some(dir) = dir_stack.pop() {
        let mut dirs = fs::read_dir(&dir).await?;


        while let Some(entry) = dirs.next_entry().await? {
        let subpath = entry.path();

        let path_type = entry.file_type().await?;
        if path_type.is_dir() {
            dir_stack.push(subpath);
        }
        else if path_type.is_file() {
            let contents = fs::read(&subpath).await?;
            let hashed = blake3::hash(&contents);
            set.insert(
                subpath.strip_prefix(&root_path)?.to_path_buf(),
                hashed
            );
        }
        
    }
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
