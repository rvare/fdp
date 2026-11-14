use std::env;
use std::io;

fn main() -> io::Result<()> {
    let mut args_iter = env::args().skip(1);

    let scwd = match args_iter.next() {
	Some(cwd) => cwd,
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
