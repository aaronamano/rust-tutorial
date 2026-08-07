// control flow
fn main() {
  let age: i32 = 4;

  if age >= 21 {
    println!("you're old enough to drink");
  }
  else {
    println!("you're NOT old enough to drink");
  }

  let condition: bool = true;
  
  let number: i32 = if condition { 1 } else { 0 };
  println!("{}", number);


}
