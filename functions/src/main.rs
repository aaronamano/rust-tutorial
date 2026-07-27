// functions
fn main() {
  my_function();
  add_two(9, 10);
  let product: i32 = multiply_two(50, 60);
  println!("product from multiply_two: {}", product);
  
}

fn my_function() {
  println!("another function");
}

fn add_two(a: i32, b: i32) {
  let c: i32 = a + b;
  println!("{} + {} = {}", a, b, c);
}

// using return
fn multiply_two(a: i32, b: i32) -> i32 {
  let c: i32 = a * b;
  return c;
}
