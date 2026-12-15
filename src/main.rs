// Copyright 2026 Richard Varela (rvare) <richardvare13@gmail.com>

use fdp::*;
use std::{env, io};

enum Slash {
    Back,
    Forward,
    Reverse,
}

fn show_help() {
    println!("Usage: fdp [OPTION] [INPUT]");
    println!("       Using fdp with no input will use current directory.");
    println!("The following options let you pick which slash to use.");
    println!("\t-b, --backslash  Convert to backslash");
    println!("\t-f, --forward    Convert to forwardslash");
    println!("\t-r, --reverse    Reverse all slashes");
}

fn main() -> io::Result<()> {
    let mut dir: Option<String> = None;
    let mut slash_type: Slash = Slash::Reverse;

    for arg in env::args().skip(1) {
        match arg.as_str() {
            "-h" | "--help" => {
                show_help();
                return Ok(());
            }
            "-b" | "--backslash" => slash_type = Slash::Back,
            "-f" | "--forwardslash" => slash_type = Slash::Forward,
            "-r" | "--reverse" => slash_type = Slash::Reverse,
            _ => dir = Some(arg),
        }
    }

    let scwd = match dir {
        Some(dir) => dir.to_string(),
        None => {
            let cwd = match env::current_dir() {
                Ok(cwd) => cwd,
                Err(err) => return Err(err),
            };
            let Some(scwd) = cwd.to_str() else {
                panic!("Given path did not contain valid unicode.");
            };
            scwd.to_string()
        }
    };

    let converted_cwd: String = match slash_type {
        Slash::Back => convert_to_backward_slash(scwd),
        Slash::Forward => convert_to_forward_slash(scwd),
        Slash::Reverse => reverse_slashes(scwd),
    };

    println!("{}", converted_cwd);

    Ok(())
}
