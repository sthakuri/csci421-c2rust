### FILE: src/dht.rs

```rust
pub mod dht {
    use std::collections::VecDeque;
    use std::mem;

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

            if migrate {
                log::info!("Migrating data during reinitialisation");
            } else {
                log::warn!("Migrate parameter is false, but migration might still be necessary.");
            }

            let mut new_hash_table = vec![None; new_hash_table_size];

            if self.dht_is_initialised() {
                let old_hash_table_size = (self.upper_bound - self.lower_bound) as usize;

                for i in 0..old_hash_table_size {
                    if let Some(item) = mem::replace(&mut self.hash_table[i], None) {
                        let absolute_position = (i as u32 + self.lower_bound);
                        if migrate && absolute_position >= new_lower_bound && absolute_position < new_upper_bound {
                            let new_index = (absolute_position - new_lower_bound) as usize;
                            new_hash_table[new_index] = Some(item);
                        } else {
                            // TODO: Return to higher level for remapping.
                            eprintln!("Forgotten... todo remap send to peer");
                        }
                    }
                }
            }

            self.hash_table = new_hash_table;
            self.lower_bound = new_lower_bound;
            self.upper_bound = new_upper_bound;

            log::info!("dht_init_table complete");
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
            log::debug!("dht_write into {}", absolute_position);
            self.hash_table[absolute_position as usize] = Some(data);
        }
    }
}
```

This Rust implementation follows the C behavior closely while adhering to Rust's safety guarantees and idioms. It uses a `Vec<Option<T>>` to represent the hash table and implements the required methods to manage it. Note that the migration logic and error handling have been simplified or left as placeholders to match the C example.