fn main(){
  let s1 = String::from("hello");
  let len = calculate_length(&s1); // passing by references
  println!("The length of '{}' is {}.", s1, len);
}

// passing by reference aka borrowing
// references are immutable by default
fn calculate_length(s: &String) -> usize {
  let length = s.len(); // len() returns the length of a string
  return length
}
