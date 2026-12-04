use std::{env, fs};

const CPP_TEMPLATE: &str = include_str!("../resources/main.cpp");
const MAKEFILE_TEMPLATE: &str = include_str!("../resources/Makefile");

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("Usage: {} <name>", args[0]);
        std::process::exit(1);
    }

    let name = &args[1];

    println!("Creating project: {name}");

    if let Err(error) = fs::create_dir_all(name) {
        eprintln!("Failed to create project directory: {error}");
        std::process::exit(1);
    }

    let cpp = CPP_TEMPLATE.replace("{{NAME}}", name);
    let makefile = MAKEFILE_TEMPLATE.replace("{{NAME}}", name);

    if let Err(error) = fs::write(format!("{name}/{name}.cpp"), cpp) {
        eprintln!("Failed to create C++ file: {error}");
        std::process::exit(1);
    }

    if let Err(error) = fs::write(format!("{name}/Makefile"), makefile) {
        eprintln!("Failed to create Makefile: {error}");
        std::process::exit(1);
    }
}
