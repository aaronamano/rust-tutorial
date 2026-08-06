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
### Methods
- Definition: Methods are functions defined within an impl block that have a parameter named self (or &self / &mut self) as their first argument.
- Usage: They are called on an instance of the type. They are designed to act on the specific data contained within that instance.
- Example: If you have an enum representing a Message, a method would be called like my_message.call(), where call is the method defined to use the data inside my_message.
### Associated Functions
- Definition: These are functions defined within an impl block that do not take self as a parameter.
- Usage: They are associated with the type itself rather than any specific instance. They are often used as constructors (e.g., String::from()) or utility functions that don't require an object instance to perform their work.
- Calling Syntax: You call them using the double colon :: syntax on the type name (e.g., Type::function_name()).

Key Takeaway:
- Use methods when you need to access or modify data associated with an instance of a struct or enum.
- Use associated functions when you need a function that belongs to the type's namespace but does not operate on a specific instance.

# Chapter 7
In Rust, the project organization system is hierarchical, allowing you to manage code complexity through **packages**, **crates**, and **modules**

## **The Rust Hierarchy**
- **Packages:** A package is created when you run `cargo new`. It is the highest level of organization and contains one or more crates. A package must have at least one crate.
- **Crates:** A crate is a collection of Rust source code files that the compiler treats as a single unit. There are two types:
    - **Binary Crate:** Executable programs (created by default with `main.rs`). A package can have any number of binary crates
    - **Library Crate:** Code designed to be used by other programs (created by default with `lib.rs`). A package can have at most one library crate.
- **Modules:** Modules allow you to organize code within a crate and control the privacy of functions, structs, and enums. You define them using the `mod` keyword.

## **Key Concepts for Management**
- **Privacy Rules:** By default, items inside a module are **private**. To make them accessible from outside their parent module, you must use the `pub` keyword
- **Paths:** To reference code in different modules, you use paths. These can be **absolute** (starting with `crate`) or **relative** (starting with `self`, `super`, or an identifier).
- **The `use` Keyword:** Instead of typing out long paths, the `use` keyword allows you to bring a path into your local scope, making your code cleaner and easier to read.
- **Separating Files:** As projects grow, you can move modules into separate files. For a module named `front_of_house`, you can create a `front_of_house.rs` file or a directory with that name containing `mod.rs` (or matching filenames) to keep your code maintainable.

## Privacy Rules
- **Default Privacy**: By default, items (modules, functions, structs, etc.) are private to their parent module. This means a parent cannot see into its child modules, but child modules can see into their parent modules.
- **The `pub` Keyword**: To make an item accessible outside its current module, you must explicitly use the pub keyword
- **Structs and Enums**:
  - For **structs**, even if the struct is marked pub, its fields remain private by default. You must mark specific fields as pub to make them accessible
  - For **enums**, if you mark the enum as pub, all of its variants are automatically public, as private variants would render the enum useless

## Module Structure and Paths
- **Module Trees**: Modules are organized hierarchically, similar to a file system, with `crate` as the root module
- **Defining Modules**: Use the mod keyword to define modules. You can define them inline using curly brackets or move them to separate files using a semicolon
- **Path Types**: To access code, you must specify a path:
  - **Absolute Paths**: Start from the crate root using `crate::`
  - **Relative Paths**: Start from the current module using the module name or the super keyword to refer to the parent module

## Packages and Crates
- **Packages**: Created via `cargo new`, a package contains one or more crates.
- **Crate Roots**:
  - `main.rs` serves as the root for a binary crate
  - `lib.rs` serves as the root for a library crate
- **Package Rules**: A package must have at least one crate and can have any number of binary crates but at most one library crate

## About `self`
In Rust's module system, the `self` keyword is used to refer to the current module when constructing relative paths

Key applications of `self` include:
- **Relative Pathing in `use` statements**: Instead of always starting an absolute path from the crate root `(crate::...)`, you can use `self` to start from your current location. For example, `use self::front_of_house::hosting;` tells the compiler to look for `front_of_house` within the module where the `use` statement is currently written
- **Nested Paths**: `self` is also useful when you need to import the parent module itself alongside its children. For instance, `use std::io::{self, Write};` brings both the io module and the Write trait into scope, using `self` to represent the io module itself

# Chapter 8
Bytes, scalar values, and grapheme clusters

# Chapter 9
In *Rust*, choosing between `panic!` and `Result` depends on whether an error is **recoverable** or **unrecoverable**

**Use Result for Recoverable Errors:**
* **Default approach:** Always favor `Result` for operations that might fail, such as opening a file, parsing user input, or network communication.
* **Error Propagation:** By returning `Result`, you allow the calling code to decide how to handle the error, making your programs more robust and graceful.

**Use panic! for Unrecoverable Errors:**
* **Exceptional circumstances:** Use `panic!` only when the program has reached a state where it cannot possibly continue (e.g., an internal invariant is violated, or a critical system component is missing).
* **Prototyping and Testing:** It is acceptable to use `panic!` (often via `unwrap()` or `expect()`) in prototype code where speed is prioritized over error handling, in example code for brevity, or in tests where you want the test to fail immediately if an expectation isn't met.
* **Known Success:** You may also use `panic!` shortcuts when you have absolute certainty a function call will succeed, such as parsing a hardcoded, valid IP address
