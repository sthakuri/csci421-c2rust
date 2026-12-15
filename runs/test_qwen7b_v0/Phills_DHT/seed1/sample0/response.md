### FILE: src/dht.rs
```rust
pub mod dht {
    use std::vec::Vec;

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

        pub fn dht_init_table(&mut self, new_lower_bound: u32, new_upper_bound: u32, _migrate: bool) -> bool {
            if new_upper_bound <= new_lower_bound {
                return false;
            }

            let new_hash_table_size = (new_upper_bound - new_lower_bound) as usize;
            let mut new_hash_table = vec![None; new_hash_table_size];

            if self.dht_is_initialised() {
                let old_hash_table_size = self.upper_bound as usize - self.lower_bound as usize;

                for i in 0..old_hash_table_size {
                    if let Some(item) = self.hash_table[i].take() {
                        let absolute_position = i + self.lower_bound as usize;
                        if absolute_position >= new_lower_bound as usize && absolute_position < new_upper_bound as usize {
                            new_hash_table[absolute_position - new_lower_bound as usize] = Some(item);
                        } else {
                            // TODO: Implement remapping logic here.
                            println!("Forgotten... todo remap send to peer");
                        }
                    }
                }

                self.hash_table.clear();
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

This translation converts the C implementation of the DHT (Distributed Hash Table) into a safe Rust implementation. The `HASHTABLE` struct holds the hash table, lower bound, and upper bound. The methods correspond to the C functions, implementing the same logic but using Rust's standard library and without any unsafe blocks. The assertions and logging logic have been adapted to match Rust conventions.