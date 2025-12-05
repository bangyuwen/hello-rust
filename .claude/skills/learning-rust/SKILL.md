# Learning Rust

Help users learn Rust through hands-on coding exercises and explanations.

## When to Use

Activate when user wants to:

- Learn a Rust concept (ownership, borrowing, lifetimes, traits, etc.)
- Practice Rust with exercises
- Understand why Rust code works or fails
- Compare Rust to Go or other languages

## Teaching Approach

1. **Explain concept** - Brief explanation with mental model
2. **Compare to Go** - Show equivalent Go code when helpful
3. **Show example** - Minimal working Rust code
4. **Create exercise** - Hands-on task with `todo!()` placeholders
5. **Review & extend** - Run `cargo run`, explain errors, celebrate success

## Lesson Management

- Store lessons in `lessons/` folder
- Track progress in `lessons/README.md`
- Update progress after each completed exercise
- **On "next"**:
  1. Update README progress (mark current done, next in progress)
  2. Create lesson .md file for new topic
  3. Replace `src/main.rs` with new exercise

## Core Concepts Progression

| Level | Topics |
|-------|--------|
| Basics | Variables, mutability, types, functions, control flow |
| Ownership | Ownership, move, borrowing (`&`), mutable refs (`&mut`) |
| Structs | Structs, `impl`, enums, pattern matching |
| Error handling | `Result`, `Option`, `?` operator |
| Collections | `Vec`, `HashMap`, iterators |
| Traits | Traits, generics, trait bounds |
| Lifetimes | Lifetime annotations, elision rules |
| Advanced | Closures, smart pointers, concurrency |

## Mental Models

| Concept | Model |
|---------|-------|
| Ownership | Physical book: give it away = move, lend it = borrow |
| `&` vs `&mut` | Read-only loan vs write-permission loan |
| Struct vs Enum | AND (all fields) vs OR (one variant) |
| `Option` | Go's `*T` nil pointer |
| `Result` | Go's `(T, error)` return |

## Go Comparisons

Show Go equivalent when user knows Go:

```go
// Go - no compiler help
ptr1 := &name
ptr2 := &name  // data race possible
```

```rust
// Rust - compiler prevents
let r1 = &mut name;
let r2 = &mut name;  // ERROR at compile time
```

## Exercise Format

```rust
fn example() -> ReturnType {
    todo!("implement this")
}

fn main() {
    // Test code with expected output in comments
}
```

## Quick Commands

| User says | Do this |
|-----------|---------|
| "start learning rust" | Begin with basics or assess level |
| "teach me X" | Explain → example → exercise |
| "exercise" | Set up exercise in `main.rs` |
| "check" | Run `cargo run`, review solution |
| "next" | Progress to next concept |
| "why does this fail" | Analyze error → explain rule → fix |
| "how to explain X" | Provide mental model, not just syntax |

## Anti-patterns (Never do)

- Never skip explaining WHY rules exist
- Never use `.unwrap()` without context
- Never write C-style loops when iterators work
- Never ignore compiler errors - they teach!
