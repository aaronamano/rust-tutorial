use std::collections::HashMap;

fn main() {
  let text = "hello world wonderful world";

  let mut map = HashMap::new();

  for word in text.split_whitespace() {
    let count = map.entry(word).or_insert(0); // count is a mutable reference and retrieves its value
    *count += 1; // gets the mutable reference of the count value and increment it
  }

  println!("{:?}", map);
}
