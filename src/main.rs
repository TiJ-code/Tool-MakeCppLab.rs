use serde::Deserialize;
use std::{
    env, fs,
    path::{Component, Path, PathBuf},
};

const CPP_TEMPLATE: &str = include_str!("../resources/main.cpp.template");
const MAKEFILE_TEMPLATE: &str = include_str!("../resources/Makefile.template");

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

fn default_templates() -> Vec<Template> {
    vec![
        Template {
            contents: CPP_TEMPLATE.to_owned(),
            output: "{{NAME}}.cpp".to_owned(),
        },
        Template {
            contents: MAKEFILE_TEMPLATE.to_owned(),
            output: "Makefile".to_owned(),
        },
    ]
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

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();

    let (config_path, project_name) = match args.as_slice() {
        [name] => (None, name.as_str()),
        [flag, path, name] if flag == "--config" => (Some(PathBuf::from(path)), name.as_str()),
        _ => {
            return Err(
                "Usage: make-lab <name>\n       make-lab --config <file.xml> <name>".into(),
            );
        }
    };

    let templates = match config_path {
        Some(path) => load_config(&path)?,
        None => default_templates(),
    };

    println!("Creating project: {project_name}");
    fs::create_dir_all(project_name)?;

    for template in templates {
        let output = template.output.replace("{{NAME}}", project_name);
        let relative_output = Path::new(&output);

        if relative_output.is_absolute()
            || relative_output
                .components()
                .any(|component| matches!(component, Component::ParentDir | Component::Prefix(_)))
        {
            return Err(
                format!("Output path must stay inside the project directory: {output}").into(),
            );
        }

        let output_path = Path::new(project_name).join(relative_output);
        if let Some(parent) = output_path.parent() {
            fs::create_dir_all(parent)?;
        }

        let contents = template.contents.replace("{{NAME}}", project_name);
        fs::write(output_path, contents)?;
    }

    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("Error: {error}");
        std::process::exit(1);
    }
}
