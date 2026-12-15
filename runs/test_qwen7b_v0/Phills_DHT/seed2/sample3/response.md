### FILE: src/dht.rs
```rust
pub mod dht {
    use std::vec::Vec;
    use std::cmp::{min, max};

    pub struct HASHTABLE<T> {
        pub hash_table: Vec<Option<T>>,
        pub lower_bound: u32,
        pub upper_bound: u32,
    }

    impl <T> HASHTABLE<T> {
        pub fn dht_init() -> Self {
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
            assert!(new_upper_bound > new_lower_bound);

            let old_hash_table_size = if self.dht_is_initialised() {
                Some(self.upper_bound - self.lower_bound)
            } else {
                None
            };

            let new_hash_table_size = new_upper_bound - new_lower_bound;

            let mut new_hash_table: Vec<Option<T>> = vec![None; new_hash_table_size as usize];

            if migrate {
                if let Some(old_hash_table_size) = old_hash_table_size {
                    for i in 0..old_hash_table_size {
                        let item = self.hash_table[i as usize].take();
                        if let Some(item) = item {
                            let absolute_position = i + self.lower_bound;
                            if absolute_position >= new_lower_bound && absolute_position < new_upper_bound {
                                new_hash_table[(absolute_position - new_lower_bound) as usize] = Some(item);
                            } else {
                                // TODO: Handle remapping to other peers
                                println!("Forgotten... todo remap send to peer");
                            }
                        }
                    }
                }
            }

            if self.dht_is_initialised() {
                drop(std::mem::replace(&mut self.hash_table, new_hash_table));
            } else {
                self.hash_table = new_hash_table;
            }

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

            let absolute_position = location - self.lower_bound;
            &self.hash_table[absolute_position as usize]
        }

        pub fn dht_write(&mut self, location: u32, data: T) {
            assert!(self.dht_is_initialised());
            assert!(location >= self.lower_bound);
            assert!(location < self.upper_bound);

            let absolute_position = location - self.lower_bound;
            self.hash_table[absolute_position as usize] = Some(data);
        }
    }
}
```

This Rust implementation closely follows the structure and behavior of the provided C code. It uses Rust's type system and standard library features to achieve the same functionality without using `unsafe` or external crates. The `HASHTABLE` struct and its methods provide the necessary functionality to manage a dynamic hash table with bounds checking and migration support.