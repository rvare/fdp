/*
Copyright 2026 Richard Varela (rvare) <richardvare13@gmail.com>
This file is part of fdp, which is released under GPL v3.

fdp is free software: you can redistribute it and/or modify it under the
terms of the GNU General Public License as published by the Free Software Foundation,
either version 3 of the License, or (at your option) any later version.

fdp is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY;
without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.
See the GNU General Public License for more details.

You should have received a copy of the GNU General Public License along with fdp.
If not, see <https://www.gnu.org/licenses/>.
*/

use fdp::*;
use std::io::{IsTerminal, Read};
use std::{env, io};

enum Slash {
    Back,
    Forward,
    Reverse,
    Escaped,
}

fn show_help() {
    println!("Usage: fdp [OPTION] [INPUT]");
    println!("       Using fdp with no input will use current directory.");
    println!("       If no option is given, default behavior is to reverse the slashes.");
    println!("The following options let you pick which slash to use.");
    println!("\t-b, --backslash      Convert to backslash");
    println!("\t-d, --remove-letter  Remove drive letter");
    println!("\t-e, --escaped        Convert to use escaped backslashes");
    println!("\t-f, --forward        Convert to forwardslash");
    println!("\t-r, --reverse        Reverse all slashes");
    println!("\t-h, --help           Show this help info");
    println!("\t-v, --version        Show version number");
}

fn main() -> io::Result<()> {
    let mut dir: Option<String> = None;
    let mut slash_type: Slash = Slash::Reverse;
    let mut remove_letter: bool = false;
    for arg in env::args().skip(1) {
        match arg.as_str() {
            "-h" | "--help" => {
                show_help();
                return Ok(());
            }
            "-v" | "--version" => {
                const VERSION: &str = env!("CARGO_PKG_VERSION");
                println!("{VERSION}");
                return Ok(());
            }
            "-b" | "--backslash" => slash_type = Slash::Back,
            "-f" | "--forwardslash" => slash_type = Slash::Forward,
            "-r" | "--reverse" => slash_type = Slash::Reverse,
            "-e" | "--escaped" => slash_type = Slash::Escaped,
            "-d" | "--remove-letter" => remove_letter = true,
            _ => dir = Some(arg),
        }
    }

    let scwd = match dir {
        Some(dir) => dir.to_string(),
        None => {
            if !io::stdin().is_terminal() {
                let mut pipe_input = String::new();
                io::stdin().read_to_string(&mut pipe_input)?;
                pipe_input
            } else {
                let cwd = env::current_dir()?;
                let Some(scwd) = cwd.to_str() else {
                    panic!("Given path did not contain valid unicode.");
                };
                scwd.to_string()
            }
        }
    };

    let mut converted_cwd: String = match slash_type {
        Slash::Back => convert_to_backward_slash(scwd),
        Slash::Forward => convert_to_forward_slash(scwd),
        Slash::Reverse => reverse_slashes(scwd),
        Slash::Escaped => convert_to_escaped_slash(scwd),
    };

    if remove_letter {
        converted_cwd = remove_drive_letter(converted_cwd);
    }

    // Change output based on if a pipe is being used.
    if io::stdout().is_terminal() {
        println!("{}", converted_cwd);
    } else {
        print!("{}", converted_cwd);
    }

    Ok(())
}
