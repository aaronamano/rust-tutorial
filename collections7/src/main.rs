// hashmaps
use std::collections::HashMap;

fn main() {
  let mut scores = HashMap::new();

  scores.insert(String::from("Blue"), 10);
  scores.insert(String::from("Blue"), 50); // overrides the previous insert

  scores.entry(String::from("Yellow")).or_insert(30);
  scores.entry(String::from("Yellow")).or_insert(40); // doesn't insert 40
}
