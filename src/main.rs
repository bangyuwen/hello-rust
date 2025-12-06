struct TextHolder<'a> {
    content: &'a str,
}

impl<'a> TextHolder<'a> {
    fn new(text: &'a str) -> TextHolder<'a> {
        TextHolder { content: text }
    }

    fn get_content(&self) -> &str {
        self.content
    }
}

fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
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

