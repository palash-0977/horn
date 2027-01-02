# HORN

<p align="center">
  <strong>A Simple. Powerful. Compiled Programming Language.</strong>
</p>

<p align="center">
  <a href="https://github.com/palash-0977/horn">
    <img src="https://img.shields.io/badge/Horn-v1.6.0-7C3AED?style=for-the-badge" />
  </a>
  <img src="https://img.shields.io/badge/Language-Rust-orange?style=for-the-badge" />
  <img src="https://img.shields.io/badge/Platform-Windows%2064--bit-blue?style=for-the-badge" />
  <img src="https://img.shields.io/badge/Status-Under%20Development-yellow?style=for-the-badge" />
</p>

<p align="center">
  <a href="https://github.com/palash-0977/horn">GitHub</a> ·
  <a href="GUIDE.md">Documentation</a> ·
  <a href="https://github.com/palash-0977/horn/releases">Releases</a> ·
  <a href="https://github.com/palash-0977/horn/issues">Issues</a>
</p>

---

## Introduction

**Horn** is a small, beginner-friendly compiled programming language written in Rust.

It is designed to make programming understandable, readable, and practical while providing useful language features and native execution.

Horn combines straightforward syntax with powerful programming capabilities, including variables, functions, collections, structs, error handling, file operations, and built-in libraries.

Horn is actively under development, with ongoing improvements to its compiler, language features, libraries, and developer experience.

## Version 1.6.0

Horn v1.6.0 continues the development of the language with an expanding set of programming capabilities and improvements.

For detailed information about language syntax and functionality, see the [Horn Language Guide](GUIDE.md).

## Key Features

### Core Language

- Variables and constants.
- Static data types.
- Functions and return values.
- Default function parameters.
- Conditional statements.
- Multiple loop types.
- Arithmetic and logical expressions.
- String interpolation.
- User input and terminal output.

### Data Structures

- Lists and list operations.
- Fixed-length arrays.
- Dictionaries and key-value storage.
- Structs and methods.
- Enumerations and pattern matching.
- Collection iteration.
- Indexing and slicing.

### Built-in Capabilities

- Runtime error handling.
- Text file reading and writing.
- JSON serialization and parsing.
- Formatted terminal tables.
- Mathematical operations.
- Random number generation.
- Date and time utilities.
- Web requests.
- Terminal game utilities.
- Importing custom source files.

### Developer Experience

- Readable source syntax.
- Helpful compiler diagnostics.
- Error messages with line information.
- Suggested corrections for certain errors.
- Native program compilation.

## Installation

### Windows (64-bit)

1. Open the [Horn Releases](https://github.com/palash-0977/horn/releases) page.
2. Download `horn-setup.exe`.
3. Run the installer.
4. Open a new PowerShell or Command Prompt window.
5. Verify your installation:

```powershell
horn -v
```

### Create a Project

Run:

```powershell
horn build
```

Navigate into the generated project:

```powershell
cd horn_project
```

Run your program:

```powershell
horn run file.horn
```

### Build from Source

Requirements:

- Rust toolchain.
- GCC, Clang, or TCC C compiler.

Clone the repository:

```powershell
git clone https://github.com/palash-0977/horn.git
cd horn
```

Install Horn:

```powershell
cargo install --path . --force
```

Check the installation:

```powershell
horn -v
```

## Hello World

Create `hello.horn`:

```rust
fn main {
    println("Hello, World!")
}
```

Execute:

```powershell
horn run hello.horn
```

Output:

```text
Hello, World!
```

## Example Program

```rust
fn greet(name: string = "Developer") {
    println("Welcome to Horn, {name}!")
}

fn add(a: int, b: int) -> int {
    return a + b
}

fn main {
    string name = input("Enter your name: ")

    greet(name)

    int result = add(20, 30)

    println("Calculation result:", result)

    if result >= 50 {
        println("Calculation successful!")
    } else {
        println("Calculation failed!")
    }
}
```

## Built-in Libraries

Horn provides additional functionality through its libraries.

| Library | Purpose |
|---|---|
| `hornmath` | Mathematical operations |
| `hornrandom` | Random number generation |
| `horndate` | Date utilities |
| `horntime` | Time utilities |
| `hornjson` | JSON processing |
| `horntables` | Terminal table formatting |
| `hornweb` | Web utilities |
| `horngame` | Terminal game utilities |

See [GUIDE.md](GUIDE.md) for usage examples.

## Documentation

The official language guide covers:

1. Installation and setup.
2. First program.
3. Printing and comments.
4. Variables and data types.
5. User input.
6. Conditional statements.
7. Loops.
8. Functions.
9. Lists.
10. Arrays.
11. Strings.
12. Structs and methods.
13. Enums and match.
14. Dictionaries.
15. Error handling.
16. File handling.
17. JSON.
18. Tables.
19. Mathematics.
20. Random numbers.
21. Date and time.
22. Web utilities.
23. Terminal games.
24. Custom file imports.

**Read the complete [Horn Language Guide](GUIDE.md).**

## Project Structure

```text
horn/
│
├── assets/
├── editors/
├── examples/
├── src/
│
├── Cargo.toml
├── Cargo.lock
├── README.md
├── GUIDE.md
├── CHANGEKLOG.md
│
├── LICENSE-MIT
├── LICENSE-APACHE
└── horn.iss
```

## Contributing

Horn welcomes feedback and contributions from developers, programmers, students, and enthusiasts.

You can contribute by:

- Reporting bugs.
- Suggesting improvements.
- Requesting new language features.
- Improving documentation.
- Submitting pull requests.
- Testing new releases.

Before submitting a bug report, check whether the issue has already been reported.

**Report issues:** https://github.com/palash-0977/horn/issues

## Development Status

Horn is currently under development.

Some features, syntax, and libraries may change in future releases. Users are encouraged to test the language and report unexpected behaviour.

## License

Horn is available under either of the following licenses:

- MIT License.
- Apache License 2.0.

You may choose either license when using the project.

The Windows installer also includes TinyCC, which is distributed under the LGPL 2.1.

See the license files for additional information.

---

<p align="center">
  <strong>HORN v1.6.0</strong>
</p>

<p align="center">
  Built with Rust. Designed for simplicity.
</p>

<p align="center">
  Developed by <a href="https://github.com/palash-0977">Palash Das</a>
</p>