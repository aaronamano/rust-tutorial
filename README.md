# How I Run Rust
## Generic Files
```
rustc <filename>.rs
./<filename>
```
*e.g.*
```
rustc hello.rs
./hello
```
## Using Cargo
```
cargo new <project-name>
cd <project-name>
cargo build
cargo run
```
# Resources I'm Using
[The Rust Lang Book](https://youtube.com/playlist?list=PLai5B987bZ9CoVR-QEIN9foz4QCJ0H2Y8&si=rG26hWS2IcaUc1AY) YouTube playlist by Let's Get Rusty (Bogdan)

[The Rust Book](https://doc.rust-lang.org/book)

# Chapter 4
## Types of memory management
|      | Pros  | Cons             |
| ------------- | ------------- | ------------- |
| Garbage Collection      | - error free<br>- faster write time       | - no control over memory<br>-slower and unpredictable runtime<br>- larger program size            |
| Manual memory management   | - control over memory<br>- faster runtime<br>- smaller program size         | - error prone<br>- slower write time            |
| Ownership model  | - control over memory<br>- error free<br>- faster runtime<br>- smaller program size   | - slower write time. learning curve (fighting with the borrow checker) |

## Stack and Heap
[Pointers and dynamic memory - stack vs heap](https://youtu.be/_8-ht2AKyH4?si=BSYdAlLReTvR7mDv)

## Ownership rules
[What Is Ownership?](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)
1. each value in Rust has a variable that's called its owner
2. there can only be one owner at a time
3. when the owner goes out of scope, the value will be dropped

## References and borrowing
[References and Borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html)

## References rules
1. at any given time, you can have either one mutable reference or any number of immutable references
2. references must always be valid

# Chapter 5
## Methods vs Associated Functions
