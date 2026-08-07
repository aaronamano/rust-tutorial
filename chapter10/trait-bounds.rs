// multiple parameters that can have different types
// item1 can have the Summary and Display traits, item2 has the Summary trait
pub fn notify(item1: &impl (Summary + Display), item2: &impl Summary) {

}

// forces item1 and item2 to have the EXACT same type
// type T has the Summary and Display trait
pub fn notify<T: Summary + Display>(item1: &T, item2: &T) {

}

// complex to read
fn some_function<T: Display + Clone, U: Clone + Debug>(t: &T, u: &U) -> i32 {

}

// simplify some_function using where
fn some_function<T, U>(t: &T, u: &U) -> i32
  where T: Display + Clone,
        U: Clone + Debug
{

}
