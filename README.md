![Horn logo](assets/horn-logo.png)

# Horn

A small, beginner-friendly compiled programming language written in Rust.

## Features

- Variables, conditions, loops and functions
- Lists, arrays, slicing and dictionaries
- Structs, methods, enums and match
- Error handling with try and catch
- Text methods and `"Hello {name}"`
- Files, JSON, web downloads and tables
- Libraries for math, random, dates, time and terminal games
- Error messages that show the line and suggest a fix

## Install

1. Download `horn-setup.exe` from https://github.com/palash-0977/horn/releases/latest (64-bit Windows).
2. Run it. If Windows warns you, choose **More info**, then **Run anyway**.
3. Open a new terminal and type `horn -v` to check the version.
4. Type `horn build`, then `cd horn_project`.
5. Edit `file.horn`, save it, and type `horn run file.horn`.

## Learn

Read [GUIDE.md](GUIDE.md) for 23 step-by-step lessons.

## Build from source

You need Rust and a C compiler (GCC, Clang or TCC).

    cargo install --path . --force

## License

MIT (LICENSE-MIT) or Apache 2.0 (LICENSE-APACHE), at your option. The Windows installer includes TinyCC, which is under the LGPL 2.1.