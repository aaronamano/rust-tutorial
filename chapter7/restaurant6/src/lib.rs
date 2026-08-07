// using a nested path here
use rand::{Rng, ErrorKind::Transient, CryptoRng};

/*
// imports std::io and std::io::Write
use std::io::{self, Write};
*/

// imports everything under io
use std::io::*;

mod front_of_house {
  pub mod hosting {
    pub fn add_to_waitlist() {}
  }
}

// the use keyword is used to bring paths into the current scope
// Instead of typing out long, absolute paths to access modules, functions, or structs throughout your code, use allows you to create a shortcut that makes your code cleaner and more readable.
pub use crate::front_of_house::hosting;
// using pub here is like export

pub fn eat_at_restaurant() {
  let secret_num = rand::thread_rng().gen_range(1, 100);

  hosting::add_to_waitlist();
  hosting::add_to_waitlist();
  hosting::add_to_waitlist();
}
