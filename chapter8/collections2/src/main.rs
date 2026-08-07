fn main() {
  // vectors are stored in heap
  // we don't know the size of vector during compile time
  let mut v = vec![1,2,3,4,5];

  // here we have a mutable vs immutable conflict
  let third = &v[2]; // immutable, difficulty accessing element once we push new element to vector
  v.push(6); // mutable, more memory will be allocated and the elements from the vector will move to different memory locations
  println!("the third element is {}", third);

  // let third = &v[20]; // gets out of bounds error and crashes in runtime

  // safer way to access index and handle out of bounds error just in case
  match v.get(2) {
    Some(third) => println!("the third element is {}", third),
    None => println!("there is no third element")
  }

}
