use markdown_ssg::lib::build;
use std::{path::PathBuf, process::ExitCode, time::Instant};

fn main() -> ExitCode {
    let start = Instant::now();

    let mut args = std::env::args().skip(1);
    let (Some(config_path), None) = (args.next(), args.next()) else {
        eprintln!("usage: markdown-ssg <config.yaml>");
        return ExitCode::from(2);
    };

    let result = build(PathBuf::from(config_path));
    println!("Time elapsed: {:?}", start.elapsed());

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
