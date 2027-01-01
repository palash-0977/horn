# Horn Language Guide (1.4.0)

## Install

1. Download `horn-setup.exe` from https://github.com/palash-0977/horn/releases/latest (64-bit Windows).
2. Run it. If Windows warns you, choose **More info**, then **Run anyway**.
3. Open a new terminal and type `horn -v` to check the version.
4. Type `horn build`, then `cd horn_project`.
5. Edit `file.horn`, save it, and type `horn run file.horn`.

## 1. Your first program

Every program starts in fn main. Save it as file.horn and type: horn run file.horn

```
fn main {
    println("Hello World")
}
```

Output:

```
Hello World
```

## 2. Printing

print stays on the same line and println ends it. Commas add a space. {name} puts a value inside text. Lines starting with // are comments.

```
fn main {
    // a comment
    string name = "Ram"
    print("Hi ")
    println(name)
    println("Age:", 12)
    println("Hello {name}")
}
```

Output:

```
Hi Ram
Age: 12
Hello Ram
```

## 3. Variables

Types: int, double, float, bool, char and string. var can change, let cannot, const is a fixed value.

```
fn main {
    int age = 12
    double price = 9.5
    bool ok = true
    var score = 10
    score += 5
    const MAX = 100
    println(age, price, ok, score, MAX)
}
```

Output:

```
12 9.5 true 15 100
```

## 4. Input

input() converts the answer to the type of the variable and asks again if it is wrong.

```
fn main {
    string name = input("Name: ")
    int age = input("Age: ")
    println("{name} will be", age + 1)
}
```

Typed: Ram, 12

Output:

```
Name: Age: Ram will be 13
```

## 5. Conditions

Compare with == != < > <= >= and join conditions with && (and), || (or), ! (not).

```
fn main {
    int marks = 72
    if marks >= 80 {
        println("Great")
    } else if marks >= 40 {
        println("Pass")
    } else {
        println("Try again")
    }
}
```

Output:

```
Pass
```

## 6. Loops

1...5 includes both ends. range(1, 5) stops before 5. while repeats while true, and loop runs until break.

```
fn main {
    for(i in 1...5) { print(i) }
    println("")
    var n = 0
    while n < 3 { n++ }
    loop {
        n++
        if n == 10 { break }
    }
    println(n)
}
```

Output:

```
12345
10
```

## 7. Functions

Reuse code with fn. Inputs can have default values, and -> gives the return type.

```
fn greet(name: string = "friend") {
    println("Hello {name}")
}
fn add(a: int, b: int) -> int {
    return a + b
}
fn main {
    greet()
    println(add(2, 3))
}
```

Output:

```
Hello friend
5
```

## 8. Lists

A list can grow and shrink. Positions start at 0. nums[1...2] takes a slice.

```
fn main {
    list<int> nums = {5, 2, 8}
    nums.add[3] = 1
    nums.replace[0] = 9
    nums.remove[1]
    nums.sort[]
    println(nums)
    println(nums[0...1], len(nums))
}
```

Output:

```
{1, 8, 9}
{1, 8} 3
```

## 9. Arrays

An array has a fixed length. Use a list when the number of items changes.

```
fn main {
    int marks[3] = {70, 80, 90}
    for(m in marks) { println(m) }
}
```

Output:

```
70
80
90
```

## 10. Text

Text methods return new text. Print the result or store it.

```
fn main {
    string t = "horn language"
    println(t.upper())
    println(t.title())
    println(t.replace("horn", "my"))
    println(t.split(" "))
    println(t[0...3])
}
```

Output:

```
HORN LANGUAGE
Horn Language
my language
{"horn", "language"}
horn
```

## 11. Structs and methods

A struct groups values. A method is a function inside it, and self means this value.

```
struct Student {
    string name
    int marks
    fn greet() {
        println("Hi {self.name}")
    }
}
fn main {
    list<Student> all = {Student("Ram", 70), Student("Raju", 90)}
    all.sort[marks, desc]
    for(s in all) { s.greet() }
}
```

Output:

```
Hi Raju
Hi Ram
```

## 12. Enums and match

An enum is a fixed set of choices. match picks the block for a value.

```
enum Color { Red, Green }
fn main {
    Color c = Color.Green
    match c {
        Color.Red { println("Stop") }
        Color.Green { println("Go") }
    }
}
```

Output:

```
Go
```

## 13. Dictionaries

A dictionary finds a value by its name.

```
fn main {
    dict marks = {"Ram": 80}
    marks["Raju"] = 75
    for(k in marks) { println(k, marks[k]) }
}
```

Output:

```
Ram 80
Raju 75
```

## 14. Handling errors

If something fails inside try, the catch block runs and the program continues.

```
fn main {
    try {
        list<int> n = {1}
        println(n[5])
    } catch err {
        println("Problem:", err)
    }
    println("Still running")
}
```

Output:

```
Problem: array index out of range
Still running
```

## 15. Files

Write, add to and read text files.

```
fn main {
    file.write("score.txt", "50")
    file.append("score.txt", "0")
    println(file.read("score.txt"))
}
```

Output:

```
500
```

## 16. JSON

JSON is a common text format for saving data.

```
import hornjson
fn main {
    dict<any> d = {"name": "Ram", "age": 12}
    string text = json.write(d)
    println(text)
    dict back = json.read(text)
    println(int(back["age"]) + 1)
}
```

Output:

```
{"name":"Ram","age":12}
13
```

## 17. Tables

Show values in a box. Other designs: double, grid, markdown and plain.

```
import horntables
fn main {
    table.list<any> t = {"name": "Ram", "age": 12}
    t["age"] = 13
    println(t)
}
```

Output:

```
+-----------+
| name: Ram |
| age: 13   |
+-----------+
```

## 18. Math

hornmath has roots, powers, rounding, totals and more.

```
import hornmath
fn main {
    list<int> n = {3, 9, 6}
    println(math.sqrt(16), math.round(3.14159, 2))
    println(math.sum(n), math.max(n), math.is_prime(7))
}
```

Output:

```
4 3.14
18 9 true
```

## 19. Random

Pick from a range or list. Your numbers will be different each time.

```
import hornrandom
fn main {
    int x = 1...20
    println(random.x)
    println(random.number(1, 6))
}
```

Output:

```
16
4
```

## 20. Date and time

Dates are written YYYY-MM-DD. Today's date and the timing shown will differ on your computer.

```
import horndate
import horntime
fn main {
    println(date.INDIA)
    println(date.days_between("2026-01-01", "2026-03-01"))
    int start = time(ms)
    sleep(100, ms)
    println(time(ms) - start >= 100)
}
```

Output:

```
01-01-2027
59
true
```

## 21. Web

Download text or a file from the internet. It needs curl and a connection.

```
import hornweb
fn main {
    try {
        println(web.get("https://example.com"))
    } catch err {
        println(err)
    }
}
```

## 22. Games

horngame reads single keys and moves the cursor, for terminal games.

```
import horngame
fn main {
    game.clear()
    game.move(5, 2)
    println("@")
    string key = game.key()
    println("You pressed {key}")
}
```

## 23. Your own files

Put functions in utils.horn, then import that file from file.horn in the same folder.

```
// utils.horn
fn hello() {
    println("Hello")
}

// file.horn
import "utils.horn"
fn main {
    hello()
}
```