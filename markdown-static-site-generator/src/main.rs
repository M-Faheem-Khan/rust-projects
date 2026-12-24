use markdown_ssg::lib::build;
use std::time::Instant;


fn main() {
    let start = Instant::now();
    let args: Vec<String> = std::env::args().collect();
    match args.len() {
        1 => {
            println!("Error: config path is required")
        }
        2 => {
            let config_path = &args[1];
            build(config_path);
        }
        _ => {
            println!("Error: arguments unrecognized {:?}", args)
        }
    }
    let duration = start.elapsed();
    println!("Time elapsed: {:?}", duration); // e.g., 1.24ms
}
