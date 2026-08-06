// vectors
fn main() {
  let a = [1,2,3];
  let mut v: Vec<i32> = Vec::new();

  // append values to vector
  v.push(1);
  v.push(2);
  v.push(3);

  {
    // another way to create a vector
    let v2 = vec![1,2,3];
  } // vector v2 and it's elements will be dropped

}
