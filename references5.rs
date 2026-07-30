fn main() {
  let reference_to_string = dangle();
}

fn dangle() -> &String {
  let s = String::from("hello");
  return &s // points to invalid memory
}
