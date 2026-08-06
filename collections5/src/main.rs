use unicode_segmentation::UnicodeSegmentation;

fn main() {
  // strings are stored as a collection of UTF-8 encoded bytes
  let s1 = String::new();
  let s2 = "initial contents";
  let s3 = s2.to_string();
  let s4 = String::from("initial contents");

  // modifying a string
  let mut s = String::from("foo");
  s.push_str("bar");
  s.push('!');
  println!("s: {}", s);

  // adding strings
  let string1 = String::from("Hello, ");
  let string2 = String::from("world!");
  let string3 = string1 + &string2;
  println!("string3: {}", string3);

  // combining strings
  let string5 = String::from("Hello, ");
  let string6 = String::from("world!");
  let string7 = format!("{}{}", string5, string6);
  println!("string4: {}", string7);

  // indexing into a string
  let hello = String::from("नमस्ते");

  for b in "नमस्ते".bytes() {
    println!("{}", b);
  }

  for c in "नमस्ते".chars() {
    println!("{}", c);
  }

  for g in "नमस्ते".graphemes(true) {
    println!("{}", g);
  }
}
