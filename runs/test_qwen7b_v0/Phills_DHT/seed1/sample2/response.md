### FILE: src/dht.rs

```rust
pub mod dht {
    use std::collections::VecDeque;

    pub struct HASHTABLE<T> {
        pub hash_table: Vec<Option<T>>,
        pub lower_bound: u32,
        pub upper_bound: u32,
    }

    impl<T> HASHTABLE<T> {
        pub fn dht_init() -> Self {
            Self {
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

            let new_hash_table_size = (new_upper_bound - new_lower_bound) as usize;
            let mut new_hash_table = vec![None; new_hash_table_size];

            if migrate && self.dht_is_initialised() {
                let old_hash_table_size = self.upper_bound - self.lower_bound;
                for i in 0..old_hash_table_size {
                    if let Some(item) = self.hash_table[i as usize].take() {
                        let absolute_position = i + self.lower_bound;
                        if absolute_position >= new_lower_bound && absolute_position < new_upper_bound {
                            new_hash_table[(absolute_position - new_lower_bound) as usize] = Some(item);
                        } else {
                            // TODO: Return to higher level for remapping.
                            println!("Forgotten... todo remap send to peer");
                        }
                    }
                }
            }

            if self.dht_is_initialised() {
                drop(self.hash_table);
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

This translation maintains the functionality of the original C code while adhering to Rust's safety guarantees. The `HASHTABLE` struct is designed to manage a dynamic array of optional values, providing methods to initialize, check initialization status, resize, read from, and write to the table. The assertions ensure that all operations respect the bounds of the table.