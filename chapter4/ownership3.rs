fn main() {
  let s = String::from("hello");
  takes_ownership(s);
  println!("{}", s); // error happens here
}

fn takes_ownership(some_string: String){
  println!("{}", some_string);
}
