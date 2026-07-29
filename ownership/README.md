# Ways to manage memory
## Garbage Collection
### Pros
- error free
- faster write time
### Cons
- no control over memory
- slower and unpredictable runtime performance
- larger program size

## Manual Memory Management
### Pros
- control over memory
- faster runtime
- smaller program size
### Cons
- error prone
- slower write time

## Ownership Model
### Pros
- control over memory
- error free
- faster runtime
- smaller program size
### Cons
- slower write time. learning curve (fighting with the borrow checker)

# Stack and Heap
[Pointers and dynamic memory - stack vs heap](https://youtu.be/_8-ht2AKyH4?si=A8wzLrnQzG2PXVG1)

# Ownership rules
1. each value in Rust has a variable that's called its owner
2. there can only be one owner at a time
3. when the owner goes out of scope, the value will be dropped
