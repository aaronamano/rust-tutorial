// performance impact
enum Option<T> {
  Some(T),
  None,
}

fn main() {
  let integer = Option::Some(5);
  let float = Option::Some(5.0);
  // two Option enums will be created, one for the integer and one for the float
  // doesn't affect performance
}

/*
enum Option_i32 {
  Some(i32),
  None,
}

enum Option_f64 {
  Some(f64),
  None,
}

fn main() {
  let integer = Option_i32::Some(5);
  let float = Option_f64::Some(5.0);
}
*/
