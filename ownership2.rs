// move vs copy
fn main() {
  let x: i32 = 5;
  let y: i32 = x; // copy

  print!("y: {}\n", y);

  /*
  let s1 = String::from("hello");
  let s2 = s1; // move (not shallow copy)
  */

  // clone string instead of moving
  let s1 = String::from("hello");
  let s2 = s1.clone();

  println!("{}, world!", s2);
}
