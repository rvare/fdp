use std::env;
use std::io;

fn main() -> std::io::Result<()> {
    let cwd = env::current_dir()?;

    let Some(scwd) = cwd.to_str() else {
        panic!("Given path did not contain valid unicode.");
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
