# This is my first open source project. So somethings may be wrong or not in the best way.

- this library use rust-std static reflect to parse tuple
- You can construct tuple from any unique type, and get a data from tuple by data type
- We provide two marco `tuple_get` and `tuple_swap`

### tuple_get

- input tuple type , need type , tuple  return data
- note: this macro will destruct tuple

```rust
    let tuple = (1, 2.58, "3");
    let data = tuple_get!((i32, f64, &str) where f64 : tuple);
    assert_eq!(data, 2.58);
```

### tuple_swap

- if you do not want to destruct tuple, you can use this macro
- input tuple type, need type, tuple, return a tuple. you need data will put at the first in return tuple 

```rust
    let tuple = (1, 2.58, "3");
    let data = tuple_swap!((i32, f64, &str) where f64 : tuple);
    assert_eq!(data, ( 2.58, 1, "3"));
```

### todo! 

- a return a ref/mut ref  from tuple 