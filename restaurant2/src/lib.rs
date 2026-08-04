// to create a module, use the `mod` keyword
// crate is its own module that gets created
mod front_of_house {
  // pub is public
  pub mod hosting {
    pub fn add_to_waitlist() {}
  }
}

pub fn eat_at_restaurant() {
  // absolute path
  crate::front_of_house::hosting::add_to_waitlist();

  // relative path
  front_of_house::hosting::add_to_waitlist();
}
