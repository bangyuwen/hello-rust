# Lesson 3: Structs and Enums

## Structs - Custom Data Types

```rust
struct User {
    name: String,
    age: u32,
}

impl User {
    // Associated function (constructor)
    fn new(name: &str, age: u32) -> User {
        User {
            name: String::from(name),
            age,  // shorthand when field = variable
        }
    }

    // Method (takes &self or &mut self)
    fn greet(&self) {
        println!("Hi, I'm {}", self.name);
    }

    // Mutable method
    fn celebrate_birthday(&mut self) {
        self.age += 1;
    }
}
```

**Key points:**
- `impl` block contains methods
- `&self` = read-only access
- `&mut self` = can modify fields
- `fn new()` is convention, not a keyword

---

## Enums - One of Many

```rust
enum Status {
    Active,
    Inactive,
    Banned { reason: String },  // variant with data
}
```

**Mental model:**
- Struct = AND (has name AND age AND status)
- Enum = OR (is Active OR Inactive OR Banned)

---

## Pattern Matching

```rust
fn check_status(status: &Status) {
    match status {
        Status::Active => println!("Welcome"),
        Status::Inactive => println!("Verify email"),
        Status::Banned { reason } => println!("Banned: {}", reason),
    }
}
```

**Must be exhaustive** - compiler error if you miss a variant.

---

## Quick Reference

| Syntax | Meaning |
|--------|---------|
| `User { name, age }` | Create struct (field shorthand) |
| `User::new()` | Associated function call |
| `user.greet()` | Method call |
| `&self` | Immutable borrow of self |
| `&mut self` | Mutable borrow of self |
| `Status::Active` | Enum variant |
| `match x { ... }` | Pattern matching |
