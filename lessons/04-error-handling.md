# Lesson 4: Error Handling

Rust has **no exceptions**. Uses enums instead.

## Option - Maybe a Value

```rust
enum Option<T> {
    Some(T),  // has value
    None,     // no value
}

fn find_user(id: u32) -> Option<String> {
    if id == 1 {
        Some(String::from("dao"))
    } else {
        None
    }
}
```

**Go equivalent:** `*T` that can be nil

---

## Result - Success or Error

```rust
enum Result<T, E> {
    Ok(T),   // success
    Err(E),  // error
}

fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err(String::from("division by zero"))
    } else {
        Ok(a / b)
    }
}
```

**Go equivalent:** `(T, error)` return tuple

---

## Handling Options and Results

### match (verbose)
```rust
match divide(10, 2) {
    Ok(n) => println!("Result: {}", n),
    Err(e) => println!("Error: {}", e),
}
```

### if let (when you only care about one case)
```rust
if let Some(name) = find_user(1) {
    println!("Found: {}", name);
}
```

### The ? operator (propagate errors)
```rust
fn read_config() -> Result<String, io::Error> {
    let content = fs::read_to_string("config.txt")?;
    Ok(content)
}
```

`?` means: If `Err`, return early. If `Ok`, unwrap.

---

## Common Methods

| Method | On | Does |
|--------|-----|------|
| `.unwrap()` | Both | Get value or panic |
| `.expect("msg")` | Both | Get value or panic with message |
| `.unwrap_or(default)` | Both | Get value or use default |
| `.is_some()` / `.is_ok()` | Both | Check if has value |
| `.map(fn)` | Both | Transform inner value |

---

## When to Use What

| Situation | Use |
|-----------|-----|
| Value might not exist | `Option<T>` |
| Operation might fail | `Result<T, E>` |
| Prototype/examples | `.unwrap()` |
| Production code | `?` or `match` |

---

## Anti-patterns

```rust
// Bad: panics on None/Err
let value = option.unwrap();

// Better: handle the error
let value = option.unwrap_or_default();

// Best: propagate with ?
let value = option?;
```
