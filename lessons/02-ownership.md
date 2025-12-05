# Lesson 2: Ownership

The most unique feature of Rust. Master this, and Rust makes sense.

---

## 2.1 The Three Rules

1. Each value has exactly **one owner**
2. When the owner goes out of scope, the value is **dropped** (freed)
3. Ownership can be **moved** or **borrowed**

---

## 2.2 Stack vs Heap

| Stack | Heap |
|-------|------|
| Fixed size, fast | Dynamic size, slower |
| `i32`, `bool`, `char`, `&str` | `String`, `Vec`, `Box` |
| Copied automatically | Moved by default |

```rust
// Stack types: copied
let a = 5;
let b = a;  // b is a COPY of a
println!("{a} {b}");  // Both work!

// Heap types: moved
let s1 = String::from("hello");
let s2 = s1;  // s2 takes OWNERSHIP, s1 is invalid
// println!("{s1}");  // ERROR: value moved
println!("{s2}");  // OK
```

---

## 2.3 Move Semantics

When you pass a heap value to a function, ownership **moves**:

```rust
fn main() {
    let name = String::from("dao");
    greet(name);        // ownership moves to greet()
    // println!("{name}");  // ERROR: name was moved
}

fn greet(n: String) {   // n takes ownership
    println!("Hello, {n}");
}  // n goes out of scope, String is dropped
```

---

## 2.4 Borrowing with References

Instead of moving, **borrow** with `&`:

```rust
fn main() {
    let name = String::from("dao");
    greet(&name);       // borrow with &
    println!("{name}"); // OK! we still own it
}

fn greet(n: &String) {  // n is a reference (borrow)
    println!("Hello, {n}");
}  // n goes out of scope, but doesn't drop the String
```

**Borrowing rules:**
- You can have **many** immutable references (`&T`)
- OR **one** mutable reference (`&mut T`)
- Never both at the same time

---

## 2.5 Mutable References

```rust
fn main() {
    let mut name = String::from("dao");
    add_greeting(&mut name);  // mutable borrow
    println!("{name}");       // "Hello, dao"
}

fn add_greeting(n: &mut String) {
    n.insert_str(0, "Hello, ");
}
```

---

## 2.6 Clone (When You Need a Copy)

```rust
let s1 = String::from("hello");
let s2 = s1.clone();  // deep copy
println!("{s1} {s2}"); // Both work!
```

**Use clone sparingly** - it copies all data.

---

## Mental Model

Think of ownership like a physical book:
- **Move:** Give your book to someone (you no longer have it)
- **Borrow (`&`):** Lend your book (they can read, you get it back)
- **Mutable borrow (`&mut`):** Lend with permission to write notes
- **Clone:** Photocopy the entire book

---

## Exercise 2

Fix this code so it compiles:

```rust
fn main() {
    let message = String::from("Hello, Rust!");
    print_twice(message);
}

fn print_twice(msg: String) {
    println!("{msg}");
    println!("{msg}");  // This fails - why?
}
```

**Hint:** Use borrowing, not ownership transfer.

---

## Common Errors and Fixes

| Error | Cause | Fix |
|-------|-------|-----|
| "value moved here" | Ownership transferred | Use `&` to borrow |
| "cannot borrow as mutable" | Need `&mut` | Add `mut` to variable and use `&mut` |
| "cannot move out of borrowed" | Trying to take ownership from ref | Clone or restructure |

---

**Next:** [03-structs-enums.md](03-structs-enums.md)
