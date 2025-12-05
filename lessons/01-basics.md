# Lesson 1: Rust Basics

## What You'll Learn
- Variables and mutability
- Basic types
- Functions
- Control flow

---

## 1.1 Variables and Mutability

In Rust, variables are **immutable by default**.

```rust
let x = 5;      // immutable - cannot change
let mut y = 5;  // mutable - can change
y = 10;         // OK
// x = 10;      // ERROR: cannot assign twice to immutable variable
```

**Why?** Immutability prevents bugs. When you see `let`, you know the value won't change. When you see `mut`, you know to watch for changes.

---

## 1.2 Basic Types

| Type | Example | Description |
|------|---------|-------------|
| `i32` | `let x: i32 = 42` | Signed 32-bit integer (default) |
| `u32` | `let x: u32 = 42` | Unsigned 32-bit integer |
| `f64` | `let x: f64 = 3.14` | 64-bit float (default) |
| `bool` | `let x: bool = true` | Boolean |
| `char` | `let x: char = 'a'` | Unicode character |
| `&str` | `let x: &str = "hello"` | String slice (borrowed) |
| `String` | `let x = String::from("hello")` | Owned string |

**Type inference:** Rust usually knows the type, so you can omit it:
```rust
let age = 18;        // Rust infers i32
let name = "dao";    // Rust infers &str
```

---

## 1.3 Functions

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b  // no semicolon = return value
}

fn greet(name: &str) {
    println!("Hello, {name}!");
}
```

**Key points:**
- Parameters must have types
- Return type after `->`
- Last expression without `;` is the return value

---

## 1.4 Control Flow

**If/else:**
```rust
let age = 19;
if age >= 18 {
    println!("Adult");
} else {
    println!("Minor");
}

// if as expression
let status = if age >= 18 { "adult" } else { "minor" };
```

**Loops:**
```rust
// loop (infinite, use break to exit)
loop {
    println!("forever");
    break;
}

// while
let mut n = 3;
while n > 0 {
    println!("{n}");
    n -= 1;
}

// for (preferred)
for i in 1..=5 {
    println!("{i}");  // 1, 2, 3, 4, 5
}
```

---

## Exercise 1

Modify `src/main.rs` to:
1. Create a function `is_adult(age: u32) -> bool`
2. Use it in main to print whether dao is an adult

**Expected output:**
```
Hello, dao!
dao is 19 years old
dao is an adult: true
```

---

## Your Current Code

```rust
fn main() {
    println!("Hello, dao!");
    let name = "dao";
    let mut age = 18;
    age += 1;
    println!("{name} is {age} years old")
}
```

You're already using:
- `let` and `let mut`
- String interpolation in `println!`
- Arithmetic operations

**Next:** Complete Exercise 1, then move to [02-ownership.md](02-ownership.md)
