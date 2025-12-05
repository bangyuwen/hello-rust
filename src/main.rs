use std::collections::HashMap;

fn count_words(text: &str) -> HashMap<String, i32> {
    // todo!("count occurrences of each word");
    text.split_whitespace()
        .fold(HashMap::new(), |mut acc, word| {
            *acc.entry(word.to_string()).or_insert(0) += 1;
            acc
        })
}

fn main() {
    let text = "hello world hello rust world world";
    let counts = count_words(text);

    for (word, count) in &counts {
        println!("{}: {}", word, count);
    }
    // Expected (order may vary):
    // hello: 2
    // world: 3
    // rust: 1
}
