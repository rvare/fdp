use std::{env, io};

fn main() -> io::Result<()> {
    let mut args_iter = env::args().skip(1).peekable();

    let scwd: String = match args_iter.next() {
        Some(arg) => match arg.as_str() {
            "-h" | "--help" => {
                println!("Usage: fdp [INPUT] or fdp (uses current directory)");
                return Ok(());
            }
            _ => arg,
        },
        None => {
            let cwd = env::current_dir()?;
            let Some(scwd) = cwd.to_str() else {
                panic!("Given path did not contain valid unicode.");
            };
            scwd.to_string()
        }
    };

    let converted_cwd: String = scwd
        .chars()
        .map(|c| match c {
            '/' => '\\',
            '\\' => '/',
            _ => c,
        })
        .collect();

    println!("{}", converted_cwd);

    Ok(())
}
