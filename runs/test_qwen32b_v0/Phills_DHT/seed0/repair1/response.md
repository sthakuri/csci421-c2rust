### FILE: src/dht.rs
```rust
pub mod dht {
    use std::vec::Vec;

    pub struct HASHTABLE<T> {
        pub hash_table: Vec<Option<T>>, 
        pub lower_bound: u32, 
        pub upper_bound: u32,
    }

    impl <T> HASHTABLE<T> {
        pub fn dht_init() -> HASHTABLE<T> {
            HASHTABLE {
                hash_table: Vec::new(),
                lower_bound: 0,
                upper_bound: 0,
            }
        }

        pub fn dht_is_initialised(&self) -> bool {
            !self.hash_table.is_empty()
        }

        pub fn dht_init_table(&mut self, new_lower_bound: u32, new_upper_bound: u32, migrate: bool) -> bool {
            if new_upper_bound <= new_lower_bound {
                return false;
            }

            let new_hash_table_size = (new_upper_bound - new_lower_bound) as usize;
            let mut new_hash_table = vec![None; new_hash_table_size];

            if migrate && self.dht_is_initialised() {
                for (i, item) in self.hash_table.iter().enumerate() {
                    let absolute_position = i as u32 + self.lower_bound;
                    if absolute_position >= new_lower_bound && absolute_position < new_upper_bound {
                        new_hash_table[(absolute_position - new_lower_bound) as usize] = item.clone();
                    } else {
                        // TODO: Handle items that are out of the new bounds
                        println!("forgotten... todo remap send to peer");
                    }
                }
            }

            self.hash_table = new_hash_table;
            self.lower_bound = new_lower_bound;
            self.upper_bound = new_upper_bound;

            true
        }

        pub fn dht_get_lower_bound(&self) -> u32 {
            assert!(self.dht_is_initialised());
            self.lower_bound
        }

        pub fn dht_get_upper_bound(&self) -> u32 {
            assert!(self.dht_is_initialised());
            self.upper_bound
        }

        pub fn dht_get_size(&self) -> u32 {
            assert!(self.dht_is_initialised());
            self.upper_bound - self.lower_bound
        }

        pub fn dht_read(&self, location: u32) -> &Option<T> {
            assert!(self.dht_is_initialised());
            assert!(location >= self.lower_bound);
            assert!(location < self.upper_bound);
            &self.hash_table[(location - self.lower_bound) as usize]
        }

        pub fn dht_write(&mut self, location: u32, data: T) {
            assert!(self.dht_is_initialised());
            assert!(location >= self.lower_bound);
            assert!(location < self.upper_bound);
            self.hash_table[(location - self.lower_bound) as usize] = Some(data);
        }
    }
}
```

The issues were related to cloning `Option<T>` values correctly. The `Option<T>` type does not implement `Clone` by default, but since `T` is generic, it's assumed that `T` implements `Clone`. Therefore, `Option<T>` will also implement `Clone`. The corrected code ensures that `item.clone()` is used properly and that the vector is initialized with `None` values directly.