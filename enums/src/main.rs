enum IpAddrKind {
  V4(u8, u8, u8, u8),
  V6(String)
}

enum Message {
  Quit,
  Move { x: i32, y: i32 },
  Write(String),
  ChangeColor(i32, i32, i32),
}

impl Message {
  fn some_function() {
    println!("Let's get Rusty");
  }
}

struct QuitMessage; // unit struct
struct MoveMessage {
  x: i32,
  y: i32,
}
struct WriteMessage(String); // tuple struct
struct ChangeColorMessage(i32, i32, i32); // tuple struct

struct IpAddr {
  kind: IpAddrKind,
  address: String,
}

fn main() {

  let localhost = IpAddrKind::V4(127, 0, 0, 1);
}

fn route(ip_kind: IpAddrKind) {

}
