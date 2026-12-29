# Horn Language Guide

Horn is a compiled language. The compiler is written in Rust; it turns Horn code into C and then into a program.

## 1. Setup

You need Rust (https://rustup.rs) and GCC or Clang.

```
horn/
├── Cargo.toml
└── src/
    └── main.rs
```

Inside the `horn` folder (repeat whenever `main.rs` changes):

```
cargo install --path . --force
```

Create and run a program:

```
horn build
cd horn_project
horn run file.horn
```

`horn build myname` picks another folder name. An existing `file.horn` is not overwritten.

## 2. Boilerplate and printing

Code goes inside `fn main`.

```
fn main {
    print("hello world1")
    print("Hello World2")
    println("Hello1")
    println("Hello2")
    print("World", nextline)
    print("World2", nextline)
    println("Age:", 12)
}
```

Output:

```
hello world1Hello World2Hello1
Hello2
World
World2
Age: 12
```

## 3. Comments

```
// one line
# also one line
/* many
   lines */
```

## 4. Variables

| Type | Holds | Example |
|---|---|---|
| `int` | whole numbers | `int x = 9` |
| `double` | precise decimals | `double d = 2.5655` |
| `float` | smaller decimals | `float f = 7.9` |
| `char` | one English character | `char a = "A"` |
| `string` | text | `string name = "Ram"` |
| `bool` | true or false | `bool ok = true` |

`let` cannot change, `var` can change, and `const` is a fixed value that may sit outside functions.

## 5. Operators and conditions

`+ - * / %`, `== != < > <= >=` (also `≤ ≥ ≠`), `&& || !`, `x++`, `x--`, `+=`, `-=`.
`int / int` drops the decimal part.

```
if x > 5 {
    println("big")
} else if x > 2 {
    println("medium")
} else {
    println("small")
}
```

## 6. Functions

```
fn add(a: int, b: int) -> int {
    return a + b
}
```

`int a` also works for inputs. Leave out `-> type` if nothing is returned.

## 7. Loops

```
for(x <= 50, x++) { }          // x must exist already
for(i in range(1, 6)) { }      // 1 2 3 4 5
for(i in range(10, 0, -3)) { } // 10 7 4 1
for(c in name) { }             // letters or items
for(n in reverse(nums)) { }    // from the end
while x < 10 { }
loop { break }
```

`break` leaves a loop; `continue` goes to the next turn.

## 8. Arrays

Fixed length, positions start at 0.

```
string students = {"raju", "ram"}
int marks[3] = {10, 20, 30}
println(students)      // {"raju", "ram"}
println(marks[0])      // 10
println(len(marks))    // 3
```

## 9. Lists

```
list<int> nums = {1,2,3,4,5,6,7,8,9}
list<string> names          // empty
list<any> mixed = {"Ram", 20, 88.5}
```

Each result starts from the full `nums`:

| Code | Result |
|---|---|
| `nums.add[10] = 11` | `{1, 2, 3, 4, 5, 6, 7, 8, 9, 11}` |
| `nums.remove[1]` | `{1, 3, 4, 5, 6, 7, 8, 9}` |
| `nums.replace[0] = 10` | `{10, 2, 3, 4, 5, 6, 7, 8, 9}` |
| `nums.ls[1] = 10` | `{2, 10, 3, 4, 5, 6, 7, 8, 9}` |
| `nums.rs[1] = 10` | `{1, 10, 2, 3, 4, 5, 6, 7, 8}` |
| `nums.reverse[]` | `{9, 8, 7, 6, 5, 4, 3, 2, 1}` |

Also `nums.sort[]`, `nums.clear[]`, `find(nums, 3)` and `contains(nums, 3)`.
Items of a `list<any>` can be stored and printed, not calculated with.

## 10. Input

```
string name = input("Name: ")
int age = input("Age: ")          // asks again if not a number
list<string> names = {$name$}     // splits at commas
```

## 11. Text

For `string t = "hello World"`:

| Code | Result |
|---|---|
| `t.upper()` | `HELLO WORLD` |
| `t.lower()`, `t.small()` | `hello world` |
| `t.capitalize()` | `Hello world` |
| `t.title()` | `Hello World` |
| `t.swapcase()` | `HELLO wORLD` |
| `t.reverse()` | `dlroW olleh` |
| `t.replace("World", "Horn")` | `hello Horn` |
| `t.count("l")` | `3` |
| `t.find("World")` | `6` |

Also `strip`, `repeat`, `contains`, `startswith`, `endswith`, `isdigit`.
`"a,b".split(",")` gives `{"a", "b"}`, and `", ".join({"a", "b"})` gives `a, b`.
To keep a change, store it: `t = t.upper()`.

## 12. Structs

```
struct Student {
    string name
    int age
}
fn main {
    Student s = Student("Ram", 12)
    s.age += 1
    println(s)        // Student{name: Ram, age: 13}
}
```

## 13. Dictionaries

```
dict marks = {"Ram": 80, "Raju": 75}
println(marks["Ram"])      // 80
marks["Rahul"] = 90
marks.remove["Raju"]
println(marks)             // {"Ram": 80, "Rahul": 90}
```

Also `len(marks)`, `contains(marks, "Ram")`, `for(k in marks)` and `dict<any>`.

## 14. Files

```
file.write("score.txt", "500")
file.append("score.txt", "0")
println(file.read("score.txt"))      // 5000
println(file.exists("score.txt"))    // true
```

## 15. Tables

```
import horntables

design card {
    corner = "*"
    side = "!"
    line = "="
    between = " -> "
    title = "Student Card"
    divider = "yes"
}

fn main {
    table.list<any> info = {"name": "Ram", "age": 12}
    println(info, "card")
}
```

Output:

```
*==============*
! Student Card !
*==============*
! name -> Ram  !
*==============*
! age -> 12    !
*==============*
```

Built-in designs: `simple`, `double`, `grid`, `markdown`, `plain`.
`info["age"] = 13` changes or adds a row; `info.remove["age"]` removes one.

## 16. Conversion and math

`str(x)`, `int("40")`, `double("2.5")`, `abs`, `min`, `max`, `sqrt`, `pow`, `round`, `random(1, 6)`.

## Default values, imports and colors

```
// utils.horn
fn greet(name: string = "friend") {
    println("Hello " + name)
}
```

```
// file.horn
import "utils.horn"
fn main {
    greet()                                 // Hello friend
    greet("Ram")                            // Hello Ram
    println("Error".color("red").bold())
}
```

Defaults are fixed values, and inputs with defaults come last. An imported file has no `fn main`; its path is relative to the file that imports it.
Colors: black, red, green, yellow, blue, magenta, cyan, white. Also `bold()` and `underline()`.

## 17. Errors

Errors show the line, point at the problem and suggest a fix:

```
error: unknown variable 'nmae'
  --> x.horn:2:13
   |     println(nmae)
   |             ^
  help: declare it first, or write "nmae" if you meant text
```

| Message | Fix |
|---|---|
| `expected int, found double` | use `double` |
| `'y' cannot be changed` | declare it with `var` |
| `'c' has size 5 but 6 values` | make the array bigger |
| `missing closing quote` | close the quote |
| `this does not change the text` | store or print the result |
| `tables need the horntables library` | add `import horntables` |
| `runtime error ... array index out of range` | use a position that exists |
| `runtime error ... key "zz" not found` | check with `contains` first |

## 18. Not supported yet

- Lists of structs or dictionaries, and passing a dictionary to a function.
- Case changes for non-English letters. Lengths and positions count bytes.
- Memory for text, lists and dictionaries is freed only when the program ends.
