fn main() {
  // integers
  let a = 98_222;
  println!("Value of a (integer/octal): {}", a);

  let b = 0xff;
  println!("Value of b (integer/hex): {}", b);

  let c = 0o77;
  println!("Value of c (integer/octal): {}", c);

  let d = 0b11110000;
  println!("Value of d (integer/binary): {}", d);

  // byte
  let e = b'A';
  println!("Value of e (byte/u8): {}", e);

  // floating point numbers
  let f = 2.0;
  println!("Value of f (float): {}", f);

  let g: f32 = 3.0;
  println!("Value of g (f32 float): {}", g);

  // addition
  let sum = 5 + 10;
  println!("Result of addition (sum): {}", sum);

  // subtraction
  let difference = 95.5 - 4.3;
  println!("Result of subtraction (difference): {}", difference);

  // multiplication
  let product = 4 * 30;
  println!("Result of multiplication (product): {}", product);

  // division
  let quotient = 56.7 / 32.2;
  println!("Result of division (quotient): {}", quotient);

  // remainder
  let remainder = 43 % 5;
  println!("Result of remainder (remainder): {}", remainder);

  // booleans
  let t = true;
  println!("Value of t (boolean): {}", t);

  let f = false; // Re-declared boolean 'f' for clarity in printing
  println!("Value of f (boolean - false): {}", f);

  // character
  let c = 'z';
  println!("Value of c (character): '{}'", c);

  let heart_eyed_cat = '😻';
  println!("Value of heart_eyed_cat (character): '{}'", heart_eyed_cat);

  // compound types
  let tup = ("let's get rusty!", 100_000);
  println!("Tuple tup: {:?}", tup);

  let (channel, sub_sount) = tup;
  println!("Tuple destructuring - channel: '{}', sub_sount: {}", channel, sub_sount);

  let sub_count = tup.1;
  println!("Sub-count from tuple element 1: {}", sub_count);

  let error_codes = [200, 404, 500];
  println!("Error codes array: {:?}", error_codes);

  let not_found = error_codes[1];
  println!("Not found code (index 1): {}", not_found);

  let byte = [0, 8];
  println!("Byte array: {:?}", byte);
}
