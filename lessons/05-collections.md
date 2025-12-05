# Lesson 5: Collections

## Vec - Dynamic Array

```rust
// Create
let mut nums: Vec<i32> = Vec::new();
let nums = vec![1, 2, 3];  // macro shorthand

// Modify
nums.push(4);           // add to end
nums.pop();             // remove from end (returns Option)
nums[0] = 10;           // index (panics if out of bounds)
nums.get(0);            // safe access (returns Option<&T>)

// Iterate
for n in &nums {        // borrow
    println!("{}", n);
}

for n in &mut nums {    // mutable borrow
    *n += 1;            // dereference to modify
}
```

**Go equivalent:** `[]int` slice

---

## HashMap - Key-Value Store

```rust
use std::collections::HashMap;

let mut scores: HashMap<String, i32> = HashMap::new();

// Insert
scores.insert(String::from("dao"), 100);

// Get (returns Option<&V>)
if let Some(score) = scores.get("dao") {
    println!("Score: {}", score);
}

// Update or insert
scores.entry(String::from("dao")).or_insert(0);

// Iterate
for (key, value) in &scores {
    println!("{}: {}", key, value);
}
```

**Go equivalent:** `map[string]int`

---

## Iterators - Functional Style

```rust
let nums = vec![1, 2, 3, 4, 5];

// Chain operations (lazy until collect)
let result: Vec<i32> = nums
    .iter()              // create iterator
    .filter(|n| **n > 2) // keep if true
    .map(|n| n * 2)      // transform
    .collect();          // build Vec

// result = [6, 8, 10]
```

### Common Iterator Methods

| Method | Does |
|--------|------|
| `.iter()` | Borrow elements (`&T`) |
| `.iter_mut()` | Mutable borrow (`&mut T`) |
| `.into_iter()` | Take ownership (`T`) |
| `.filter(predicate)` | Keep matching elements |
| `.map(transform)` | Transform each element |
| `.collect()` | Build a collection |
| `.sum()` | Sum all elements |
| `.count()` | Count elements |
| `.find(predicate)` | First match (Option) |

---

## Common Patterns

### Word counting
```rust
use std::collections::HashMap;

let text = "hello world hello";
let mut counts: HashMap<&str, i32> = HashMap::new();

for word in text.split_whitespace() {
    *counts.entry(word).or_insert(0) += 1;
}
```

### Filter and transform
```rust
let names = vec!["dao", "alice", "bob"];
let long_names: Vec<&str> = names
    .iter()
    .filter(|n| n.len() > 3)
    .copied()
    .collect();
```

---

## Quick Reference

| Task | Code |
|------|------|
| Create empty Vec | `Vec::new()` or `vec![]` |
| Create with values | `vec![1, 2, 3]` |
| Add element | `v.push(x)` |
| Get safely | `v.get(i)` → `Option<&T>` |
| Create HashMap | `HashMap::new()` |
| Insert | `map.insert(k, v)` |
| Get or insert | `map.entry(k).or_insert(v)` |
