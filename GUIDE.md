# Horn Programming Language
## Official Language Documentation

**Version: 1.6.0**

Horn is a small, beginner-friendly compiled programming language written in Rust. It focuses on readable syntax, useful programming features, and native execution.

This documentation explains the language from the basics to its built-in libraries.

---

# Table of Contents

### Part I — Getting Started
1. Introduction to Horn
2. Installation
3. Project Setup
4. Your First Program
5. Printing and Comments

### Part II — Language Fundamentals
6. Variables and Constants
7. Data Types
8. User Input
9. Operators and Expressions
10. Conditional Statements
11. Loops
12. Functions
13. Return Values and Default Parameters

### Part III — Data Structures
14. Lists
15. Arrays
16. Strings and Text Operations
17. Structs and Methods
18. Enums and Match
19. Dictionaries

### Part IV — Advanced Language Features
20. Error Handling
21. File Handling
22. JSON Processing
23. Tables and Formatting
24. Importing Custom Files

### Part V — Standard Libraries
25. Mathematics (`hornmath`)
26. Random Numbers (`hornrandom`)
27. Date Utilities (`horndate`)
28. Time Utilities (`horntime`)
29. Web Utilities (`hornweb`)
30. Terminal Games (`horngame`)

### Part VI — Reference
31. CLI Commands
32. Operators Reference
33. Data Types Reference
34. Common Errors and Troubleshooting
35. Development Status

---

# PART I — GETTING STARTED

# 1. Introduction to Horn

Horn is a compiled programming language designed to make programming accessible without sacrificing useful programming capabilities.

The language is implemented in Rust and supports a range of programming concepts, including:

- Variables and constants.
- Functions and reusable code.
- Conditional statements and loops.
- Lists, arrays, and dictionaries.
- Structs, methods, and enums.
- Error handling.
- File operations.
- JSON processing.
- Mathematical utilities.
- Date and time operations.
- Web utilities.
- Terminal-based game utilities.

## 1.1 Design Philosophy

Horn focuses on three main principles.

**Simplicity**

The syntax is designed to be easy to read and understand.

**Practicality**

Horn includes useful language features and libraries for everyday programming tasks.

**Performance**

Horn follows a compiled execution model and supports native program generation.

## 1.2 Source Files

Horn programs use the `.horn` file extension.

Example:

```text
hello.horn
main.horn
calculator.horn
```

---

# 2. Installation

## 2.1 Windows Installation

Horn provides a Windows 64-bit installer.

1. Visit the official releases page:

   https://github.com/palash-0977/horn/releases

2. Download `horn-setup.exe`.
3. Run the installer.
4. Follow the installation instructions.
5. Open a new PowerShell or Command Prompt window.

Verify the installation:

```powershell
horn -v
```

## 2.2 Compiler Requirements

When building Horn from source, you need:

- Rust toolchain.
- GCC, Clang, or TCC.

## 2.3 Build from Source

Clone the repository:

```powershell
git clone https://github.com/palash-0977/horn.git
```

Enter the project directory:

```powershell
cd horn
```

Install Horn:

```powershell
cargo install --path . --force
```

Verify:

```powershell
horn -v
```

## 2.4 Updating Horn

Download the latest installer from the releases page and follow its installation instructions.

---

# 3. Project Setup

Horn provides a project creation command.

Open your terminal and execute:

```powershell
horn build
```

The command generates a project directory.

Navigate into it:

```powershell
cd horn_project
```

A typical project can contain:

```text
horn_project/
│
├── file.horn
├── utils.horn
└── data.txt
```

You can organize your source files according to your project requirements.

## Running Your Project

```powershell
horn run file.horn
```

---

# 4. Your First Program

Let's create your first Horn program.

Create a file named:

```text
hello.horn
```

Write:

```rust
fn main {
    println("Hello, World!")
}
```

Run:

```powershell
horn run hello.horn
```

Output:

```text
Hello, World!
```

## Understanding the Program

| Code | Description |
|---|---|
| `fn` | Declares a function |
| `main` | Main program function |
| `{ }` | Defines a code block |
| `println()` | Prints text with a newline |

The `main` function is the entry point of a Horn program.

---

# 5. Printing and Comments

## 5.1 print()

The `print()` function displays information without automatically moving to the next line.

Example:

```rust
fn main {
    print("Hello ")
    print("Horn")
}
```

Output:

```text
Hello Horn
```

## 5.2 println()

The `println()` function displays information and moves to the next line.

```rust
fn main {
    println("Hello")
    println("World")
}
```

Output:

```text
Hello
World
```

## 5.3 Multiple Arguments

You can pass multiple values to the printing functions.

```rust
fn main {
    string name = "Palash"
    int age = 13

    println("Name:", name)
    println("Age:", age)
}
```

Output:

```text
Name: Palash
Age: 13
```

## 5.4 String Interpolation

Horn supports inserting variable values into strings using `{name}`.

```rust
fn main {
    string name = "Horn"

    println("Welcome to {name}!")
}
```

Output:

```text
Welcome to Horn!
```

## 5.5 Comments

Comments help explain code and are ignored during normal execution.

Use `//` to write a comment.

```rust
fn main {
    // This is a comment

    println("Hello Horn")
}
```

---

# PART II — LANGUAGE FUNDAMENTALS

# 6. Variables and Constants

Variables store information that can be used throughout a program.

Horn supports different declaration styles.

## 6.1 Typed Variables

```rust
fn main {
    int age = 13
    string name = "Palash"
    double price = 99.50

    println(name)
    println(age)
    println(price)
}
```

## 6.2 var

Use `var` for mutable variables.

```rust
fn main {
    var score = 10

    score = 20

    println(score)
}
```

Output:

```text
20
```

## 6.3 let

Use `let` for immutable variables.

```rust
fn main {
    let number = 100

    println(number)
}
```

A `let` variable cannot be reassigned.

## 6.4 const

Use `const` for constant values.

```rust
fn main {
    const MAX = 100

    println(MAX)
}
```

Constants are intended for values that should remain fixed.

## 6.5 Compound Assignment

Horn supports compound assignment operators.

```rust
fn main {
    var number = 10

    number += 5

    println(number)
}
```

Output:

```text
15
```

---

# 7. Data Types

Data types determine what kind of information a variable stores.

Horn supports the following documented basic types.

| Data type | Description | Example |
|---|---|---|
| `int` | Integer numbers | `10` |
| `float` | Floating-point numbers | `3.14` |
| `double` | Double-precision numbers | `99.50` |
| `bool` | Boolean values | `true` |
| `char` | Single characters | `'A'` |
| `string` | Text | `"Hello"` |

## 7.1 Integer

```rust
fn main {
    int number = 100
    println(number)
}
```

## 7.2 Floating-Point Numbers

```rust
fn main {
    float temperature = 36.5
    double price = 99.99

    println(temperature)
    println(price)
}
```

## 7.3 Boolean

Boolean values represent true or false.

```rust
fn main {
    bool is_active = true
    bool is_finished = false

    println(is_active)
    println(is_finished)
}
```

## 7.4 Character

```rust
fn main {
    char grade = 'A'

    println(grade)
}
```

## 7.5 String

```rust
fn main {
    string language = "Horn"

    println(language)
}
```

---

# 8. User Input

The `input()` function allows users to enter information while a program is running.

## 8.1 Reading Text

```rust
fn main {
    string name = input("Enter your name: ")

    println("Hello {name}")
}
```

## 8.2 Reading Numbers

```rust
fn main {
    int age = input("Enter your age: ")

    println("Your age is {age}")
}
```

## 8.3 Multiple Inputs

```rust
fn main {
    string name = input("Name: ")
    int age = input("Age: ")

    println("Name:", name)
    println("Age:", age)
}
```

## 8.4 Input Type Conversion

Horn converts the entered value according to the declared variable type.

If the entered value is invalid for that type, the input operation asks again.

---

# 9. Operators and Expressions

Operators perform operations on values and variables.

## 9.1 Arithmetic Operators

| Operator | Operation |
|---|---|
| `+` | Addition |
| `-` | Subtraction |
| `*` | Multiplication |
| `/` | Division |
| `%` | Modulus |

Example:

```rust
fn main {
    int a = 20
    int b = 5

    println(a + b)
    println(a - b)
    println(a * b)
    println(a / b)
    println(a % b)
}
```

Output:

```text
25
15
100
4
0
```

## 9.2 Comparison Operators

| Operator | Description |
|---|---|
| `==` | Equal |
| `!=` | Not equal |
| `>` | Greater than |
| `<` | Less than |
| `>=` | Greater than or equal |
| `<=` | Less than or equal |

Example:

```rust
fn main {
    int a = 10
    int b = 20

    println(a < b)
    println(a == b)
}
```

## 9.3 Logical Operators

| Operator | Description |
|---|---|
| `&&` | Logical AND |
| `||` | Logical OR |
| `!` | Logical NOT |

Example:

```rust
fn main {
    bool a = true
    bool b = false

    println(a && b)
    println(a || b)
    println(!a)
}
```

## 9.4 Increment and Decrement

```rust
fn main {
    var number = 10

    number++
    println(number)

    number--
    println(number)
}
```

## 9.5 Assignment Operators

```rust
fn main {
    var number = 10

    number += 5
    number -= 2

    println(number)
}
```

---

# 10. Conditional Statements

Conditional statements allow a program to make decisions.

Horn supports `if`, `else if`, and `else`.

## 10.1 if

```rust
fn main {
    int age = 18

    if age >= 18 {
        println("Adult")
    }
}
```

## 10.2 if-else

```rust
fn main {
    int number = 10

    if number > 0 {
        println("Positive")
    } else {
        println("Not positive")
    }
}
```

## 10.3 else if

```rust
fn main {
    int marks = 85

    if marks >= 90 {
        println("Grade A+")
    } else if marks >= 75 {
        println("Grade A")
    } else if marks >= 50 {
        println("Grade B")
    } else {
        println("Fail")
    }
}
```

## 10.4 Combining Conditions

```rust
fn main {
    int age = 20
    bool has_id = true

    if age >= 18 && has_id {
        println("Access granted")
    } else {
        println("Access denied")
    }
}
```

---

# 11. Loops

Loops repeat a block of code.

Horn supports `for`, `while`, and `loop`.

## 11.1 for Loop

```rust
fn main {
    for(i in 1...5) {
        println(i)
    }
}
```

Output:

```text
1
2
3
4
5
```

The `...` range includes both endpoints.

## 11.2 range()

The `range(start, end)` function produces a range that stops before the ending value.

```rust
fn main {
    for(i in range(1, 5)) {
        println(i)
    }
}
```

## 11.3 while Loop

A `while` loop continues while its condition is true.

```rust
fn main {
    var number = 1

    while number <= 5 {
        println(number)
        number++
    }
}
```

## 11.4 loop

The `loop` statement repeats until it encounters `break`.

```rust
fn main {
    var number = 0

    loop {
        number++

        if number == 5 {
            break
        }
    }

    println(number)
}
```

## 11.5 break

`break` terminates the current loop.

```rust
fn main {
    for(i in 1...10) {
        if i == 5 {
            break
        }

        println(i)
    }
}
```

---

# 12. Functions

Functions organize code into reusable blocks.

A function is declared using `fn`.

## 12.1 Basic Function

```rust
fn greet() {
    println("Hello from Horn!")
}

fn main {
    greet()
}
```

## 12.2 Function Parameters

Functions can accept parameters.

```rust
fn greet(name: string) {
    println("Hello {name}")
}

fn main {
    greet("Palash")
}
```

## 12.3 Multiple Parameters

```rust
fn add(a: int, b: int) {
    println(a + b)
}

fn main {
    add(10, 20)
}
```

## 12.4 Return Values

Use `->` to specify a return type.

```rust
fn add(a: int, b: int) -> int {
    return a + b
}

fn main {
    int result = add(10, 20)

    println(result)
}
```

## 12.5 Default Parameters

Functions can have default parameter values.

```rust
fn greet(name: string = "Friend") {
    println("Hello {name}")
}

fn main {
    greet()
    greet("Palash")
}
```

Output:

```text
Hello Friend
Hello Palash
```

---

# PART III — DATA STRUCTURES

# 13. Lists

Lists store multiple values and can grow or shrink.

## 13.1 Creating a List

```rust
fn main {
    list<int> numbers = {10, 20, 30, 40}

    println(numbers)
}
```

## 13.2 Accessing Elements

List positions start at index zero.

```rust
fn main {
    list<int> numbers = {10, 20, 30}

    println(numbers[0])
    println(numbers[1])
}
```

Output:

```text
10
20
```

## 13.3 Adding Elements

```rust
fn main {
    list<int> numbers = {1, 2, 3}

    numbers.add[3] = 4

    println(numbers)
}
```

## 13.4 Replacing Elements

```rust
fn main {
    list<int> numbers = {10, 20, 30}

    numbers.replace[0] = 100

    println(numbers)
}
```

## 13.5 Removing Elements

```rust
fn main {
    list<int> numbers = {10, 20, 30}

    numbers.remove[1]

    println(numbers)
}
```

## 13.6 Sorting

```rust
fn main {
    list<int> numbers = {5, 2, 8, 1}

    numbers.sort[]

    println(numbers)
}
```

## 13.7 List Length

Use `len()` to obtain the number of elements.

```rust
fn main {
    list<int> numbers = {10, 20, 30}

    println(len(numbers))
}
```

## 13.8 List Slicing

Slicing extracts a portion of a list.

```rust
fn main {
    list<int> numbers = {10, 20, 30, 40, 50}

    println(numbers[1...3])
}
```

## 13.9 Iterating Through Lists

```rust
fn main {
    list<int> numbers = {10, 20, 30}

    for(number in numbers) {
        println(number)
    }
}
```

---

# 14. Arrays

Arrays store multiple values in a fixed-length structure.

Unlike lists, their length is declared when they are created.

## 14.1 Creating an Array

```rust
fn main {
    int marks[3] = {70, 80, 90}

    println(marks)
}
```

## 14.2 Accessing Elements

```rust
fn main {
    int marks[3] = {70, 80, 90}

    println(marks[0])
    println(marks[1])
    println(marks[2])
}
```

## 14.3 Iterating Through Arrays

```rust
fn main {
    int marks[3] = {70, 80, 90}

    for(mark in marks) {
        println(mark)
    }
}
```

## 14.4 Arrays vs Lists

| Feature | Arrays | Lists |
|---|---|---|
| Length | Fixed | Can change |
| Indexing | Supported | Supported |
| Iteration | Supported | Supported |
| Slicing | Check supported syntax | Supported |

Use arrays when you know the number of elements in advance. Use lists when you need a collection that can grow or shrink.

---

# 15. Strings and Text Operations

Strings store text and support several built-in methods.

## 15.1 Creating Strings

```rust
fn main {
    string message = "Hello Horn"

    println(message)
}
```

## 15.2 Uppercase

The `upper()` method converts text to uppercase.

```rust
fn main {
    string text = "hello horn"

    println(text.upper())
}
```

Output:

```text
HELLO HORN
```

## 15.3 Title Case

The `title()` method converts text to title case.

```rust
fn main {
    string text = "hello horn language"

    println(text.title())
}
```

Output:

```text
Hello Horn Language
```

## 15.4 Replace

The `replace()` method replaces matching text.

```rust
fn main {
    string text = "Hello World"

    println(text.replace("World", "Horn"))
}
```

Output:

```text
Hello Horn
```

## 15.5 Split

The `split()` method divides a string using a separator.

```rust
fn main {
    string text = "apple banana orange"

    println(text.split(" "))
}
```

## 15.6 String Slicing

```rust
fn main {
    string text = "Programming"

    println(text[0...3])
}
```

## 15.7 String Interpolation

```rust
fn main {
    string language = "Horn"
    string version = "1.6.0"

    println("{language} version {version}")
}
```

---

# 16. Structs and Methods

Structs group related information into a single data structure.

## 16.1 Creating a Struct

```rust
struct Student {
    string name
    int marks
}

fn main {
    Student student = Student("Palash", 95)

    println(student.name)
    println(student.marks)
}
```

## 16.2 Struct Methods

Methods are functions declared inside a struct.

```rust
struct Student {
    string name
    int marks

    fn greet() {
        println("Hello {self.name}")
    }
}

fn main {
    Student student = Student("Palash", 95)

    student.greet()
}
```

## 16.3 The self Keyword

The `self` keyword refers to the current struct instance.

It allows methods to access the fields of the current object.

## 16.4 Lists of Structs

```rust
struct Student {
    string name
    int marks

    fn greet() {
        println("Hello {self.name}")
    }
}

fn main {
    list<Student> students = {
        Student("Ram", 70),
        Student("Raju", 90)
    }

    for(student in students) {
        student.greet()
    }
}
```

## 16.5 Sorting Struct Lists

Horn supports sorting a struct list by a field.

```rust
struct Student {
    string name
    int marks
}

fn main {
    list<Student> students = {
        Student("Ram", 70),
        Student("Raju", 90)
    }

    students.sort[marks, desc]

    for(student in students) {
        println(student.name, student.marks)
    }
}
```

---

# 17. Enums and Match

Enums represent a fixed set of possible values.

## 17.1 Creating an Enum

```rust
enum Color {
    Red,
    Green,
    Blue
}
```

## 17.2 Using Enums

```rust
enum Color {
    Red,
    Green,
    Blue
}

fn main {
    Color color = Color.Green

    println(color)
}
```

## 17.3 Match Statements

The `match` statement selects a block based on a value.

```rust
enum Color {
    Red,
    Green
}

fn main {
    Color color = Color.Green

    match color {
        Color.Red {
            println("Stop")
        }

        Color.Green {
            println("Go")
        }
    }
}
```

## 17.4 When to Use Enums

Enums are useful when a value must represent one of a predefined set of choices.

Examples include:

- Application states.
- Traffic light colors.
- Game states.
- User roles.

---

# 18. Dictionaries

Dictionaries store information using key-value pairs.

## 18.1 Creating a Dictionary

```rust
fn main {
    dict marks = {
        "Ram": 80,
        "Raju": 90
    }

    println(marks)
}
```

## 18.2 Accessing Values

```rust
fn main {
    dict marks = {
        "Ram": 80,
        "Raju": 90
    }

    println(marks["Ram"])
}
```

## 18.3 Adding or Updating Values

```rust
fn main {
    dict marks = {
        "Ram": 80
    }

    marks["Palash"] = 95

    println(marks["Palash"])
}
```

## 18.4 Iterating Through Dictionaries

```rust
fn main {
    dict marks = {
        "Ram": 80,
        "Raju": 90
    }

    for(k in marks) {
        println(k, marks[k])
    }
}
```

## 18.5 Typed Dictionaries

```rust
fn main {
    dict<any> student = {
        "name": "Palash",
        "age": 13
    }

    println(student["name"])
    println(student["age"])
}
```

---

# PART IV — ADVANCED LANGUAGE FEATURES

# 19. Error Handling

Error handling allows a program to respond to runtime problems.

Horn provides `try` and `catch`.

## 19.1 try

The `try` block contains code that may produce an error.

## 19.2 catch

The `catch` block handles an error.

Example:

```rust
fn main {
    try {
        list<int> numbers = {10, 20}

        println(numbers[10])
    } catch err {
        println("Error:", err)
    }

    println("Program continues")
}
```

Output:

```text
Error: array index out of range
Program continues
```

## 19.3 Why Use Error Handling?

Error handling is useful for:

- Invalid list indexes.
- File operations.
- Web requests.
- JSON processing.
- Other runtime failures.

It helps prevent unexpected failures from stopping the remaining program logic when an error can be handled.

---

# 20. File Handling

Horn provides file operations for working with text files.

## 20.1 Writing Files

Use `file.write()` to write content to a file.

```rust
fn main {
    file.write("data.txt", "Hello Horn!")
}
```

## 20.2 Appending Files

Use `file.append()` to add content.

```rust
fn main {
    file.append("data.txt", "\nNew content")
}
```

## 20.3 Reading Files

Use `file.read()` to read file content.

```rust
fn main {
    string content = file.read("data.txt")

    println(content)
}
```

## 20.4 Complete Example

```rust
fn main {
    file.write("score.txt", "50")

    file.append("score.txt", "0")

    string result = file.read("score.txt")

    println(result)
}
```

Output:

```text
500
```

## 20.5 File Handling Notes

- File paths are supplied as strings.
- Writing replaces existing file content.
- Appending adds content to the file.
- Reading returns the file content as text.

Use `try` and `catch` when file operations may fail.

---

# 21. JSON Processing

JSON is a common data format used for storing and exchanging structured information.

Horn provides JSON functionality through `hornjson`.

## 21.1 Importing the Library

```rust
import hornjson
```

## 21.2 Converting Data to JSON

Use `json.write()` to serialize data.

```rust
import hornjson

fn main {
    dict<any> student = {
        "name": "Palash",
        "age": 13
    }

    string text = json.write(student)

    println(text)
}
```

Output:

```json
{"name":"Palash","age":13}
```

## 21.3 Reading JSON

Use `json.read()` to parse JSON text.

```rust
import hornjson

fn main {
    string text = "{\"name\":\"Ram\",\"age\":12}"

    dict back = json.read(text)

    println(back["name"])
    println(back["age"])
}
```

## 21.4 Type Conversion

The `int()` conversion can be used to convert a value to an integer.

```rust
import hornjson

fn main {
    string text = "{\"age\":12}"

    dict data = json.read(text)

    int age = int(data["age"])

    println(age + 1)
}
```

---

# 22. Tables and Formatting

Horn provides table-style output through `horntables`.

## 22.1 Importing

```rust
import horntables
```

## 22.2 Creating a Table

```rust
import horntables

fn main {
    table.list<any> student = {
        "name": "Palash",
        "age": 13
    }

    println(student)
}
```

Example output:

```text
+-----------+
| name: Palash |
| age: 13   |
+-----------+
```

Exact spacing depends on the selected formatting style.

## 22.3 Updating Table Values

```rust
import horntables

fn main {
    table.list<any> student = {
        "name": "Ram",
        "age": 12
    }

    student["age"] = 13

    println(student)
}
```

## 22.4 Table Styles

The documented table styles include:

| Style | Description |
|---|---|
| Standard | Standard table formatting |
| Double | Double-line formatting |
| Grid | Grid-style formatting |
| Markdown | Markdown-compatible output |
| Plain | Plain text formatting |

The exact API for selecting an individual style should be checked against the installed `horntables` implementation.

---

# 23. Importing Custom Files

Horn allows you to organize code into multiple source files.

## 23.1 Project Structure

```text
my_project/
│
├── main.horn
└── utils.horn
```

## 23.2 Create a Utility File

In `utils.horn`:

```rust
fn greet() {
    println("Hello from utils!")
}
```

## 23.3 Import the File

In `main.horn`:

```rust
import "utils.horn"

fn main {
    greet()
}
```

Run:

```powershell
horn run main.horn
```

Output:

```text
Hello from utils!
```

## 23.4 Benefits of Multiple Files

Organizing programs into separate files helps:

- Keep source code organized.
- Reuse functions.
- Separate application features.
- Maintain larger projects.

---

# PART V — STANDARD LIBRARIES

# 24. Mathematics — hornmath

The `hornmath` library provides mathematical utilities.

## 24.1 Importing

```rust
import hornmath
```

## 24.2 Square Root

Use `math.sqrt()`.

```rust
import hornmath

fn main {
    println(math.sqrt(16))
}
```

Output:

```text
4
```

## 24.3 Rounding

Use `math.round()`.

```rust
import hornmath

fn main {
    println(math.round(3.14159, 2))
}
```

Output:

```text
3.14
```

## 24.4 Sum

Use `math.sum()` to calculate the sum of a collection.

```rust
import hornmath

fn main {
    list<int> numbers = {3, 9, 6}

    println(math.sum(numbers))
}
```

Output:

```text
18
```

## 24.5 Maximum

Use `math.max()` to obtain the maximum value.

```rust
import hornmath

fn main {
    list<int> numbers = {3, 9, 6}

    println(math.max(numbers))
}
```

Output:

```text
9
```

## 24.6 Prime Number Checking

Use `math.is_prime()` to check whether a number is prime.

```rust
import hornmath

fn main {
    println(math.is_prime(7))
}
```

Output:

```text
true
```

## 24.7 Complete Example

```rust
import hornmath

fn main {
    list<int> numbers = {3, 9, 6}

    println(math.sqrt(16))
    println(math.round(3.14159, 2))
    println(math.sum(numbers))
    println(math.max(numbers))
    println(math.is_prime(7))
}
```

---

# 25. Random Numbers — hornrandom

The `hornrandom` library provides random number utilities.

## 25.1 Importing

```rust
import hornrandom
```

## 25.2 Random Values

The library supports the documented random value interfaces.

```rust
import hornrandom

fn main {
    int x = 1...20

    println(random.x)
    println(random.number(1, 6))
}
```

The values can change every time the program runs.

## 25.3 Random Number Example

A simple dice-style example:

```rust
import hornrandom

fn main {
    println("Dice:", random.number(1, 6))
}
```

Example output:

```text
Dice: 4
```

The result is random and may differ on subsequent runs.

---

# 26. Date Utilities — horndate

The `horndate` library provides date-related utilities.

## 26.1 Importing

```rust
import horndate
```

## 26.2 India Date

The `date.INDIA` value provides the documented India date utility.

```rust
import horndate

fn main {
    println(date.INDIA)
}
```

The returned date depends on the current date.

## 26.3 Days Between Dates

Use `date.days_between()` to calculate the difference between two dates.

Dates use the `YYYY-MM-DD` format.

```rust
import horndate

fn main {
    int days = date.days_between(
        "2026-01-01",
        "2026-03-01"
    )

    println(days)
}
```

Output:

```text
59
```

## 26.4 Complete Example

```rust
import horndate

fn main {
    println(date.INDIA)

    println(
        date.days_between(
            "2026-01-01",
            "2026-03-01"
        )
    )
}
```

---

# 27. Time Utilities — horntime

The `horntime` library provides time-related utilities.

## 27.1 Importing

```rust
import horntime
```

## 27.2 Reading Time

The `time()` function can be used to obtain time values.

Example:

```rust
import horntime

fn main {
    println(time(ms))
}
```

## 27.3 Measuring Execution Time

```rust
import horntime

fn main {
    int start = time(ms)

    sleep(100, ms)

    int finish = time(ms)

    println(finish - start)
}
```

The measured duration is expressed in milliseconds.

## 27.4 Sleeping

Use `sleep()` to pause execution.

```rust
import horntime

fn main {
    println("Starting")

    sleep(1000, ms)

    println("Finished")
}
```

The program pauses for approximately one second.

---

# 28. Web Utilities — hornweb

The `hornweb` library provides web utilities.

It requires an internet connection and curl.

## 28.1 Importing

```rust
import hornweb
```

## 28.2 GET Requests

Use `web.get()` to retrieve content from a URL.

```rust
import hornweb

fn main {
    try {
        string response = web.get("https://example.com")

        println(response)
    } catch err {
        println("Request failed:", err)
    }
}
```

## 28.3 Error Handling

Network requests can fail because of:

- No internet connection.
- Invalid URLs.
- Server errors.
- Connection timeouts.
- Missing curl installation.

Use `try` and `catch` to handle failures.

## 28.4 Requirements

Before using `hornweb`, ensure:

1. An internet connection is available.
2. curl is installed and accessible.
3. The requested website is reachable.

---

# 29. Terminal Games — horngame

The `horngame` library provides terminal utilities for creating simple interactive programs and games.

## 29.1 Importing

```rust
import horngame
```

## 29.2 Clearing the Terminal

```rust
import horngame

fn main {
    game.clear()

    println("New Screen")
}
```

## 29.3 Moving the Cursor

Use `game.move()` to move the terminal cursor.

```rust
import horngame

fn main {
    game.clear()

    game.move(5, 2)

    println("@")
}
```

## 29.4 Reading Keyboard Input

Use `game.key()` to read a key.

```rust
import horngame

fn main {
    string key = game.key()

    println("You pressed {key}")
}
```

## 29.5 Creating a Simple Interactive Program

```rust
import horngame

fn main {
    game.clear()

    println("Welcome to Horn Games")

    println("Press a key:")

    string key = game.key()

    println("You pressed {key}")
}
```

## 29.6 Available Utilities

| Utility | Description |
|---|---|
| `game.clear()` | Clears the terminal |
| `game.move(x, y)` | Moves the cursor |
| `game.key()` | Reads keyboard input |

---

# PART VI — REFERENCE

# 30. CLI Commands

The following commands are documented for the Horn command-line interface.

| Command | Purpose |
|---|---|
| `horn -v` | Display version information |
| `horn build` | Generate a project |
| `horn run file.horn` | Run a Horn source file |

## 30.1 Checking the Version

```powershell
horn -v
```

## 30.2 Creating a Project

```powershell
horn build
```

## 30.3 Running a Program

```powershell
horn run file.horn
```

## 30.4 Building from Source

```powershell
cargo install --path . --force
```

---

# 31. Operators Reference

## Arithmetic Operators

| Operator | Description |
|---|---|
| `+` | Addition |
| `-` | Subtraction |
| `*` | Multiplication |
| `/` | Division |
| `%` | Modulus |

## Comparison Operators

| Operator | Description |
|---|---|
| `==` | Equal |
| `!=` | Not equal |
| `>` | Greater than |
| `<` | Less than |
| `>=` | Greater than or equal |
| `<=` | Less than or equal |

## Logical Operators

| Operator | Description |
|---|---|
| `&&` | AND |
| `||` | OR |
| `!` | NOT |

## Assignment Operators

| Operator | Description |
|---|---|
| `=` | Assign |
| `+=` | Add and assign |
| `-=` | Subtract and assign |

## Increment and Decrement

| Operator | Description |
|---|---|
| `++` | Increment |
| `--` | Decrement |

---

# 32. Data Types Reference

| Type | Purpose |
|---|---|
| `int` | Integer |
| `float` | Floating-point |
| `double` | Double-precision |
| `bool` | Boolean |
| `char` | Character |
| `string` | Text |
| `list<T>` | List of values |
| `dict` | Key-value collection |
| `dict<any>` | Dictionary with mixed values |
| `table.list<any>` | Table-style collection |

Additional user-defined types include:

- Structs.
- Enums.
- Fixed-length arrays.

---

# 33. Common Errors and Troubleshooting

## 33.1 horn Is Not Recognized

Error:

```text
'horn' is not recognized as an internal or external command
```

Possible solutions:

1. Confirm Horn is installed.
2. Check that the installation directory is included in PATH.
3. Open a new terminal.
4. Run `horn -v` again.

## 33.2 Source File Not Found

Check that:

- The file exists.
- The filename is correct.
- You are in the correct directory.
- The `.horn` extension is correct.

## 33.3 Invalid Input

When using typed `input()`, enter a value that matches the expected type.

For example, an `int` variable requires valid integer input.

## 33.4 List Index Out of Range

Incorrect:

```rust
fn main {
    list<int> numbers = {10, 20}

    println(numbers[5])
}
```

Correct:

```rust
fn main {
    list<int> numbers = {10, 20}

    println(numbers[0])
}
```

## 33.5 Web Request Failure

Check:

- Internet connectivity.
- curl installation.
- URL correctness.
- Website availability.

## 33.6 Import Problems

Check that:

- The library name is correct.
- The required library is available.
- The imported source file exists.
- The filename and extension are correct.

## 33.7 Compiler Errors

When Horn reports a compilation error:

1. Read the error message.
2. Check the reported line.
3. Review the surrounding code.
4. Verify variable names and data types.
5. Check braces and function declarations.

---

# 34. Best Practices

For clean and maintainable Horn programs:

1. Use descriptive variable names.
2. Keep functions focused on individual tasks.
3. Use appropriate data types.
4. Organize larger projects into multiple files.
5. Handle possible runtime errors.
6. Use lists and arrays appropriately.
7. Avoid unnecessary repeated code.
8. Keep documentation updated.
9. Test programs before publishing.
10. Report compiler issues with reproducible examples.

---

# 35. Development Status

Horn v1.6.0 is part of the ongoing development of the Horn programming language.

Horn is still under development. Language syntax, compiler behaviour, standard libraries, and available features may change in future versions.

Developers and users are encouraged to:

- Experiment with Horn.
- Test its features.
- Report bugs.
- Suggest improvements.
- Contribute to the project.

## Official Links

**GitHub Repository**

https://github.com/palash-0977/horn

**Latest Releases**

https://github.com/palash-0977/horn/releases

**Issue Tracker**

https://github.com/palash-0977/horn/issues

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