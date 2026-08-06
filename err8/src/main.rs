use std::fs::File;
use std::error::Error;

// the main function returns Result or Option types
fn main() -> Result<(), Box<dyn Error>> {
  let f = File::open("hello.txt")?; // won't work in main unless specified in the return type
  Ok(())
}
