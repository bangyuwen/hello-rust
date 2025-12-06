# Lesson 6: Traits & Generics

## Traits - Shared Behavior

Traits define functionality a type must provide (like Go interfaces).

```rust
trait Summary {
    fn summarize(&self) -> String;

    // Default implementation (optional)
    fn preview(&self) -> String {
        format!("Read more: {}", self.summarize())
    }
}

struct Article {
    title: String,
    content: String,
}

impl Summary for Article {
    fn summarize(&self) -> String {
        self.title.clone()
    }
}
```

**Go equivalent:** `interface { Summarize() string }`

---

## Generics - Type Parameters

```rust
// Generic function
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

// Generic struct
struct Point<T> {
    x: T,
    y: T,
}

impl<T> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }
}
```

---

## Trait Bounds - Constraining Generics

```rust
// Single bound
fn print_summary<T: Summary>(item: &T) {
    println!("{}", item.summarize());
}

// Multiple bounds
fn complex<T: Summary + Clone>(item: &T) { ... }

// where clause (cleaner for many bounds)
fn process<T, U>(t: &T, u: &U) -> String
where
    T: Summary + Clone,
    U: Debug,
{
    format!("{:?}: {}", u, t.summarize())
}
```

---

## Common Std Traits

| Trait | Purpose | Derive? |
|-------|---------|---------|
| `Debug` | `{:?}` formatting | Yes |
| `Clone` | Explicit copy | Yes |
| `Copy` | Implicit copy (stack only) | Yes |
| `PartialEq` | `==` comparison | Yes |
| `Eq` | Total equality | Yes |
| `PartialOrd` | `<`, `>` comparison | Yes |
| `Ord` | Total ordering | Yes |
| `Default` | Default value | Yes |
| `Display` | `{}` formatting | No |

```rust
#[derive(Debug, Clone, PartialEq)]
struct User {
    name: String,
    age: u32,
}
```

---

## impl Trait - Simplified Returns

```rust
// Return type that implements a trait
fn make_iterator() -> impl Iterator<Item = i32> {
    vec![1, 2, 3].into_iter()
}

// As parameter (same as generic bound)
fn process(item: impl Summary) {
    println!("{}", item.summarize());
}
```

---

## Exercise

Implement a `Describable` trait for different shapes:

```rust
trait Describable {
    fn describe(&self) -> String;
    fn kind(&self) -> &str;
}

struct Circle {
    radius: f64,
}

struct Rectangle {
    width: f64,
    height: f64,
}

// TODO: Implement Describable for Circle and Rectangle

fn print_shape<T: Describable>(shape: &T) {
    println!("{}: {}", shape.kind(), shape.describe());
}

fn main() {
    let circle = Circle { radius: 5.0 };
    let rect = Rectangle { width: 10.0, height: 20.0 };

    print_shape(&circle);   // Circle: radius 5
    print_shape(&rect);     // Rectangle: 10 x 20
}
```

---

## Quick Reference

| Task | Code |
|------|------|
| Define trait | `trait Name { fn method(&self); }` |
| Implement trait | `impl Trait for Type { ... }` |
| Generic function | `fn name<T>(x: T)` |
| Trait bound | `fn name<T: Trait>(x: T)` |
| Multiple bounds | `T: Trait1 + Trait2` |
| Derive common traits | `#[derive(Debug, Clone)]` |
| Return impl | `fn foo() -> impl Trait` |
