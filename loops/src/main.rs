// loops
fn main() {
  /*
  loop {
    println!("again!"); // this will run infinitely unless you put 'break'
    // break;
  };
  */

  // generic loop
  let mut counter = 0;
  loop {
    counter += 1;
    println!("{}", counter);

    if counter == 10 {
      break counter; // returns counter after loop breaks
    }
  };

  println!();

  // while loop
  let mut number = 3;
  while number != 0 {
    println!("{}!", number);
    number -= 1;
  }
  println!("BLAST OFF!!!");

  println!();

  // for loop
  let arr: [i32; _] = [10, 20, 30, 40, 50];
  for element in arr.iter() {
    println!("the value is: {}", element);
  }

  // specifies a range 1 <= number < 4 or from 1 to 3
  for number in 1..4 {
    println!("the value is: {}", number); // prints out 1, 2, 3
  }

}
