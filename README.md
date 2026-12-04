# make-lab

`make-lab` should be a small command-line tool for quickly creating simple C++ lab projects.

It takes a name as an argument and creates a directory containing a C++ source file and a Makefile configured for that file.

The original version of this tool was written as a shell script. The goal of this project is to learn Rust by migrating that tool from Bash to Rust while keeping the same functionality.

# Goal

The main goal of this project is to learn Rust.

Instead of starting with a completely new project, I decided to migrate one of my existing shell tools to Rust.
This gives me something small and useful to work on while learning the language and its ecosystem.

The Rust version eventually provide the same functionality as the original Bash implementation, while giving me the opportunity to learn how common shell operations can be implemented in Rust.

# Usage

```
./make-lab <name>
```

For example:
```
./make-lab hello-world
```

creates:
```
hello-world/
├── hello-world.cpp
└── Makefile
```

You can provide an XML configuration to choose template files and output paths:

```
./make-lab --config resources/config.xml hello-world
```

The configuration lists each template file and its output path. Paths to templates
are relative to the XML file, and `{{NAME}}` is replaced with the project name in
both template contents and output paths. The built-in C++ and Makefile templates
are used when no configuration is provided.

The generated `hello-world.cpp` contains a basic C++ program, while the `Makefile` can be used to build, run and clean the project.

```
cd hello-world

make
make run
make clean
```

# Building

Build the project using Cargo

```
cargo build --release
```

The resulting executable can be found in:

```
target/release/make-lab
```

# License

This project is licensed under the [Apache-2.0 License](LICENSE).
