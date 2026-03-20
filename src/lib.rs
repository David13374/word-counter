use core::fmt;
use std::{fs::File, io::{BufRead, BufReader}};

#[derive(Clone, Copy)]
pub enum SearchType {
    LINES,
    WORDS,
    CHARS
}

impl fmt::Display for SearchType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SearchType::LINES => write!(f, "lines"),
            SearchType::WORDS => write!(f, "words"),
            SearchType::CHARS => write!(f, "chars"),
        }
    }
}

pub struct Config {
    search_type: SearchType,
    file_paths: Vec<String>,
}

impl Config {
    fn build(args: &[String]) -> Result<Config, Box<dyn std::error::Error>> {
        let mut args = args.iter().skip(1);

        let mut search_type = SearchType::LINES;
        let mut positional = Vec::new();

        while let Some(arg) = args.next() {
            match arg.as_str() {
                "-l" => search_type = SearchType::LINES,
                "-c" => search_type = SearchType::CHARS,
                "-w" => search_type = SearchType::WORDS,
                _ => positional.push(arg),
            }
        }

        if positional.is_empty() {
            return Err("Missing file paths!".into());
        }

        let file_paths = positional
        .iter()
        .map(|x| x.to_string())
        .collect();

        Ok(Config { 
            search_type: search_type, 
            file_paths: file_paths, 
        })
    }

    pub fn file_paths(&self) -> &[String] {
        &self.file_paths
    }

    pub fn search_type(&self) -> &SearchType {
        &self.search_type
    }
}

pub fn process_files(config: &Config, verbose: bool) -> Result<u128, Box<dyn std::error::Error>> {
    let mut total = 0;
    for file_path in config.file_paths() {
        let file_path = file_path.to_string();

        let file = File::open(&file_path)?;
        let buffer = BufReader::new(file);

        let mut file_total = 0;
        for line in buffer.lines() {
            let line = line?;

            file_total += count(&line, config.search_type())
        }

        if verbose {
            println!("File {} contains {} {}", file_path, file_total, config.search_type())
        }
        total += file_total as u128;
    }

    Ok(total)
}

pub fn build_config(args: &[String]) -> Result<Config, Box<dyn std::error::Error>> {
    Config::build(args)
}


// Could use line.split_whitespace().count() but its no fun
fn count_words(line: &str) -> u64 {
    let mut total: u64 = 0;
    let line = line.as_bytes();
    for idx in 0..line.len() {
        if (idx == 0 || line[idx - 1].is_ascii_whitespace()) && !line[idx].is_ascii_whitespace() {
            total += 1
        }
    }

    total
}

// Could count chars with line.len() but its no fun
fn count_chars(line: &str) -> u64 {
    let mut total: u64 = 0;
    for _ in line.as_bytes() {
        total += 1
    }

    total
}

pub fn count(line: &str, search_type: &SearchType) -> u64 {
    match search_type {
        SearchType::LINES => return 1,
        SearchType::WORDS => return count_words(line),
        SearchType::CHARS => return count_chars(line),
    }
}

#[cfg(test)]
mod test {
    use super::*;
    
    const FILE1: &str = "test1.txt";
    const FILE2: &str = "test2.txt";


    fn count_all(files: &[&str]) -> Result<(u128, u128, u128), Box<dyn std::error::Error>> {
        let (lines, words, chars) = (
            process_files(&Config {
                search_type: SearchType::LINES,
                file_paths: files.iter().map(|f| f.to_string()).collect()
            },
            false
        ),
            process_files(&Config {
                search_type: SearchType::WORDS,
                file_paths: files.iter().map(|f| f.to_string()).collect()
            },
            false
        ),
            process_files(&Config {
                search_type: SearchType::CHARS,
                file_paths: files.iter().map(|f| f.to_string()).collect()
            },
            false
        ),
        );

        Ok((lines?, words?, chars?))
    }

    #[test]
    fn test1() -> Result<(), Box<dyn std::error::Error>> {
        let (lines, words, chars) = count_all(&[FILE1])?;
        
        assert_eq!(lines, 19);
        assert_eq!(words, 277);
        assert_eq!(chars, 1835);

        Ok(())
    }

    #[test]
    fn test2() -> Result<(), Box<dyn std::error::Error>> {
        let (lines, words, chars) = count_all(&[FILE2])?;

        assert_eq!(lines, 5);
        assert_eq!(words, 105);
        assert_eq!(chars, 587);

        Ok(())
    }

    #[test]
    fn test3() -> Result<(), Box<dyn std::error::Error>> {
        let (lines, words, chars) = count_all(&[FILE1, FILE2])?;

        assert_eq!(lines, 24);
        assert_eq!(words, 382);
        assert_eq!(chars, 2422);

        Ok(())
    }
}