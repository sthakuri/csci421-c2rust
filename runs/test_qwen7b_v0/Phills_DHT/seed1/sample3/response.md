### FILE: src/dht.rs
```rust
pub mod dht {
    use std::sync::{Arc, Mutex};

    pub struct HASHTABLE<T> {
        pub hash_table: Arc<Mutex<Vec<Option<T>>>>,
        pub lower_bound: u32, 
        pub upper_bound: u32,
    }

    impl <T> HASHTABLE<T> {
        pub fn dht_init() -> Self {
            Self {
                hash_table: Arc::new(Mutex::new(Vec::new())),
                lower_bound: 0,
                upper_bound: 0,
            }
        }

        pub fn dht_is_initialised(&self) -> bool {
            !self.hash_table.lock().unwrap().is_empty()
        }

        pub fn dht_init_table(&mut self, new_lower_bound: u32, new_upper_bound: u32, migrate: bool) -> bool {
            assert!(new_upper_bound > new_lower_bound);

            let mut new_hash_table = vec![None; (new_upper_bound - new_lower_bound) as usize];
            if migrate {
                let current_hash_table = self.hash_table.lock().unwrap();
                if !current_hash_table.is_empty() {
                    for (i, item) in current_hash_table.iter().enumerate() {
                        if let Some(data) = item {
                            let absolute_position = i as u32 + self.lower_bound;
                            if absolute_position >= new_lower_bound && absolute_position < new_upper_bound {
                                new_hash_table[(absolute_position - new_lower_bound) as usize] = Some(data.clone());
                            }
                        }
                    }
                }
            }

            self.hash_table.lock().unwrap().clear();
            self.hash_table.lock().unwrap().extend(new_hash_table);
            self.lower_bound = new_lower_bound;
            self.upper_bound = new_upper_bound;
            true
        }

        pub fn dht_get_lower_bound(&self) -> u32 {
            self.lower_bound
        }

        pub fn dht_get_upper_bound(&self) -> u32 {
            self.upper_bound
        }

        pub fn dht_get_size(&self) -> u32 {
            self.upper_bound - self.lower_bound
        }

        pub fn dht_read(&self, location: u32) -> &Option<T> {
            &self.hash_table.lock().unwrap()[((location - self.lower_bound) as usize)]
        }

        pub fn dht_write(&mut self, location: u32, data: T) {
            self.hash_table.lock().unwrap()[((location - self.lower_bound) as usize)] = Some(data);
        }
    }
}
```
This Rust implementation follows the interface provided in `src/dht.h`, closely mirrors the behavior of the corresponding C code, and uses thread-safe synchronization primitives from the Rust standard library to manage shared state without unsafe code.