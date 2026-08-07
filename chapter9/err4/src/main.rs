use std::fs::File;

fn main() {
  // let f = File::open("hello.txt").unwrap();
  let f = File::open("hello.txt").expect("failed to open hello.txt");

  /*
  // you can use .unwrap() to replace the match expression below
  let f = match f {
    Ok(file) => file,
    Err(error) => panic!("problem opening the file {:?}", error),
  };
  */

}
