struct User {
  username: String,
  email: String,
  sign_in_count: u64,
  active: bool,
}

fn main() {
  let mut user1 = User {
    email: String::from("aaron@mail.com"),
    username: String::from("aaronamano"),
    active: true,
    sign_in_count: 1
  };

  println!("user1 data: {}, {}, {}, {}", user1.email, user1.username, user1.active, user1.sign_in_count);

  let name = user1.username;
  println!("name: {}", name);

  user1.username = String::from("aaroncedric");
  println!("name: {}", user1.username);
  println!("user1 updated data: {}, {}, {}, {}", user1.email, user1.username, user1.active, user1.sign_in_count);

  let user2 = build_user(String::from("kyle@mail.com"), String::from("kyle123"));

  println!("user2 data: {}, {}, {}, {}", user2.email, user2.username, user2.active, user2.sign_in_count);

  let user3 = User {
    email: String::from("james@mail.com"),
    username: String::from("james2005"),
    ..user2 // gets "active: true" and "sign_in_count: 1" from user2
  };

  println!("user3 data: {}, {}, {}, {}", user3.email, user3.username, user3.active, user3.sign_in_count);
}

fn build_user(email: String, username: String) -> User {
  User {
    email: email,
    username: username,
    active: true,
    sign_in_count: 1
  }
}
