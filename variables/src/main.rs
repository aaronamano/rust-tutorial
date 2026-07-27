// variables
fn main() {
  // using mut lets you change the variable's value
  let mut x: i32 = 5;
  println!("the value of x is: {}", x);
  x = 6;
  println!("the value of x is: {}", x);

  // best practice to have constant varaibles all caps
  const SUBSCRIBER_COUNT: u32 = 100000;
  print!("i have {} subscribers on youtube\n", SUBSCRIBER_COUNT);

  // example of shadowing
  let y: i32 = 67;
  println!("the value of y is: {}", y);
  let y: i32 = 41;
  println!("the value of y is: {}", y);
}
