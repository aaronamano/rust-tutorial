use std::fmt::{Debug, Display};

// trait bounds
pub struct NewsArticle {
  pub author: String,
  pub headline: String,
  pub content: String,
}

impl Summary for NewsArticle {
  fn summarize_author(&self) -> String {
    format!("{}", self.author)
  }
}

pub struct Tweet {
  pub username: String,
  pub content: String,
  pub reply: bool,
  pub retweet: bool,
}

impl Summary for Tweet {
  fn summarize_author(&self) -> String {
    format!("@{}", self.username)
  }
  fn summarize(&self) -> String {
    format!("{}: {}", self.username, self.content)
  }
}

pub trait Summary {
  fn summarize_author(&self) -> String;

  fn summarize(&self) -> String {
    format!("(Read more from {}...)", self.summarize_author())
  }
}

pub fn notify(item: &impl Summary) {
  println!("Breaking news! {}", item.summarize());
}

// equivalent to notify function above
// pub fn notify<T: Summary>(item: &T) {
//   println!("Breaking news! {}", item.summarize());
// }





fn main() {
  let tweet = Tweet {
    username: String::from("@johndoe"),
    content: String::from("Hello World"),
    reply: false,
    retweet: false
  };

  let article = NewsArticle {
    author: String::from("John Doe"),
    headline: String::from("The Sky is Falling"),
    content: String::from("The ski isn't actually falling")
  };

  notify(&article);
}
