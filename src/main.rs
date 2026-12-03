use std::error::Error;

mod day1;
mod day2;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().collect();

    match args[1].as_str() {
        "1" => day1::run()?,
        "2" => day2::run()?,
        _ => println!("No day selected"),
    }

    Ok(())
}
