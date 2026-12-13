use std::{
    env,
    fs::{self, exists},
};

fn main() {
    let args: Vec<String> = env::args().collect();
    // grep = _command_ + _path_;
    let config = Config::build(&args);

    println!("{}, in {}", config.query, config.file_path);

    let contents =
        fs::read_to_string(config.file_path).expect("This file is not exists or not valid");

    println!("With text:\n {contents}");
}

struct Config {
    query: String,
    file_path: String,
}

// function named "new" doesn't failed, so we calling his "build".

impl Config {
    fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("Not enough arguments");
        }

        let query = args[1].clone();
        let file_path = args[2].clone();

        Ok(Config {query, file_path})
    }
}
