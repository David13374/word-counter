use std::env;
use word_counter::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    let config = build_config(&args)?;
    let total = process_files(&config, true)?;

    println!("Total count of {} is {}", config.search_type(), total);

    Ok(())
}