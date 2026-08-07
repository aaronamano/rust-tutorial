fn main() {
  let s1 = gives_ownership();
  println!("s1 = {}", s1);
}

fn gives_ownership() -> String {
  let some_string = String::from("hello");

  return some_string
}
