#[derive(Debug)]
struct Rectangle {
  width: u32,
  height: u32
}

// impl stores the methods for the Rectangle struct
// methods use the self parameter
impl Rectangle {
  fn area(&self) -> u32 {
    return self.width * self.height
  }

  fn can_hold(&self, other: &Rectangle) -> bool {
    return self.width > other.width && self.height > other.height
  }
}

impl Rectangle {
  // associated function
  // associated functions don't use the self parameter
  fn square(size: u32) -> Rectangle {
    Rectangle {
      width: size,
      height: size
    }
  }
}

fn main() {
  let rectangle = Rectangle {
    width: 30,
    height: 50
  };

  // smaller rectangle
  let rectangle1 = Rectangle {
    width: 20,
    height: 40
  };

  // larger rectangle
  let rectangle2 = Rectangle {
    width: 40,
    height: 50
  };

  // how to invoke associated function
  let rectangle3 = Rectangle::square(25);

  println!("rectangle3: {:#?}", rectangle3);
  println!("rectangle 3 area: {}", rectangle3.area());

  // how to invoke a method
  println!("rectangle can hold rectangle1: {}", rectangle.can_hold(&rectangle1));
  println!("rectangle can hold rectangle2: {}", rectangle.can_hold(&rectangle2));

  println!("rectangle: {:#?}", rectangle);

  // how to invoke a method
  println!("area of rectangle is {} square pixels", rectangle.area());
}
