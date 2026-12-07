#![forbid(unsafe_code)]
//! sigmaos-xfsprogs — allowlisted xfsprogs tool wrapper for SigmaOS.

use std::env;
use std::path::PathBuf;
use std::process::{exit, Command};

const TOOLS: &[&str] = &[
    "xfs_info",
    "xfs_db",
    "xfs_repair",
    "xfs_quota",
    "xfs_growfs",
    "xfs_admin",
];

fn which(prog: &str) -> Option<PathBuf> {
    for dir in env::split_paths(&env::var_os("PATH")?) {
        let cand = dir.join(prog);
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-xfsprogs <tool> [args]");
    eprintln!("tools: {}", TOOLS.join(", "));
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let tool = &args[0];
    if tool == "list" || tool == "status" {
        for t in TOOLS {
            match which(t) {
                Some(p) => println!("  = {t} ({})", p.display()),
                None => println!("  - {t}"),
            }
        }
        return;
    }
    if !TOOLS.contains(&tool.as_str()) {
        eprintln!("sigmaos-xfsprogs: tool not allowed: {tool}");
        usage();
    }
    let Some(path) = which(tool) else {
        eprintln!("sigmaos-xfsprogs: {tool} not found; install xfsprogs");
        exit(1);
    };
    match Command::new(&path).args(&args[1..]).status() {
        Ok(s) => exit(s.code().unwrap_or(1)),
        Err(e) => {
            eprintln!("sigmaos-xfsprogs: failed to run {tool}: {e}");
            exit(1);
        }
    }
}
