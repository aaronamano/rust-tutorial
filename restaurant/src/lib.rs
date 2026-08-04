// to create a module, use the `mod` keyword
// `crate` is its own module that gets created
mod front_of_house {
  fn add_to_waitlist() {}
  fn seat_at_table() {}
}

pub fn eat_at_restaurant() {
  fn take_order() {}
  fn serve_order() {}
  fn take_payment() {}
}
