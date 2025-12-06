# Lesson 7: Lifetimes

Lifetimes ensure references are valid as long as they're used. The compiler usually infers them, but sometimes you must be explicit.

## The Problem Lifetimes Solve

```rust
// Won't compile - which input does the return borrow from?
fn longest(x: &str, y: &str) -> &str {
    if x.len() > y.len() { x } else { y }
}
```

The compiler doesn't know if the returned reference lives as long as `x` or `y`.

---

## Lifetime Annotations

```rust
// 'a is a lifetime parameter - "returned ref lives as long as both inputs"
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
```

**Read as:** "The returned reference will be valid for the shorter of the two input lifetimes."

---

## Syntax

```
&'a T      // reference with lifetime 'a
&'a mut T  // mutable reference with lifetime 'a
```

- `'a` is just a name (convention: short lowercase)
- `'static` = lives for entire program (string literals)

---

## Lifetime in Structs

When a struct holds references, it needs lifetime annotations:

```rust
struct Excerpt<'a> {
    part: &'a str,  // borrowed data
}

impl<'a> Excerpt<'a> {
    fn level(&self) -> i32 {
        3
    }

    // Return type borrows from self
    fn announce(&self, message: &str) -> &str {
        println!("{}", message);
        self.part
    }
}
```

---

## Lifetime Elision Rules

The compiler infers lifetimes when patterns are clear:

```rust
// You write:
fn first_word(s: &str) -> &str { ... }

// Compiler infers:
fn first_word<'a>(s: &'a str) -> &'a str { ... }
```

**Three rules the compiler applies:**

1. Each reference param gets its own lifetime
2. If exactly one input lifetime, output gets that lifetime
3. If `&self` or `&mut self`, output gets self's lifetime

---

## Common Patterns

### Returning owned data (no lifetime needed)
```rust
fn make_greeting(name: &str) -> String {
    format!("Hello, {}!", name)  // Returns owned String
}
```

### Returning reference from one input
```rust
fn first_char(s: &str) -> &str {
    &s[0..1]  // Compiler infers lifetime
}
```

### Returning reference from multiple inputs
```rust
fn pick<'a>(a: &'a str, b: &'a str, use_first: bool) -> &'a str {
    if use_first { a } else { b }
}
```

---

## Static Lifetime

```rust
// String literals have 'static lifetime
let s: &'static str = "I live forever";

// Generic with static bound
fn print_static<T: std::fmt::Display + 'static>(t: T) {
    println!("{}", t);
}
```

---

## Exercise

Fix the lifetime errors in this code:

```rust
struct TextHolder {
    content: &str,
}

impl TextHolder {
    fn new(text: &str) -> TextHolder {
        TextHolder { content: text }
    }

    fn get_content(&self) -> &str {
        self.content
    }
}

fn longest(x: &str, y: &str) -> &str {
    if x.len() > y.len() { x } else { y }
}

fn main() {
    let text = String::from("hello world");
    let holder = TextHolder::new(&text);
    println!("Content: {}", holder.get_content());

    let a = "short";
    let b = "much longer";
    println!("Longest: {}", longest(a, b));
}
```

---

## Quick Reference

| Pattern | Annotation |
|---------|------------|
| Single input ref | Elided (auto) |
| Multiple input refs, one output | Need `<'a>` |
| Struct with ref field | `struct Foo<'a> { field: &'a T }` |
| Static (lives forever) | `&'static str` |
| Method returning self ref | Elided (rule 3) |
