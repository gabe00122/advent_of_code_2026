use anyhow::Result;

mod day1;
mod day2;
mod day3;
mod day4;

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();

    match args[1].as_str() {
        "1" => day1::run()?,
        "2" => day2::run()?,
        "3" => day3::run()?,
        "4" => day4::run()?,
        _ => println!("No day selected"),
    }

    Ok(())
}
