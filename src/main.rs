use serde::Deserialize;
use std::{
    env, fs,
    path::Path,
};

const CPP_TEMPLATE: &str = include_str!("../resources/main.cpp");
const MAKEFILE_TEMPLATE: &str = include_str!("../resources/Makefile");

#[derive(Debug, Deserialize)]
#[serde(rename = "make-lab")]
struct Config {
    #[serde(rename = "@version")]
    version: u32,
    files: Files,
}

#[derive(Debug, Deserialize)]
struct Files {
    #[serde(rename = "file")]
    file: Vec<FileEntry>,
}

#[derive(Debug, Deserialize)]
struct FileEntry {
    template: String,
    output: String,
}

struct Template {
    contents: String,
    output: String,
}

fn load_config(config_path: &Path) -> Result<Vec<Template>, Box<dyn std::error::Error>> {
    let xml = fs::read_to_string(config_path)?;
    let config: Config = quick_xml::de::from_str(&xml)?;

    if config.version != 1 {
        return Err(format!("Unsupported config version: {}", config.version).into());
    }

    let config_dir = config_path.parent().unwrap_or_else(|| Path::new("."));

    config
        .files
        .file
        .into_iter()
        .map(|entry| {
            let template_path = config_dir.join(entry.template);
            let contents = fs::read_to_string(&template_path)?;

            Ok(Template {
                contents,
                output: entry.output,
            })
        })
        .collect()
}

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
