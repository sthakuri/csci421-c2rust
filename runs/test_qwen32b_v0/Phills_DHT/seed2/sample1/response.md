### FILE: src/dht.rs
```rust
pub mod dht {
    use std::vec::Vec;
    use std::option::Option;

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
                for i in 0..self.hash_table.len() {
                    if let Some(item) = &self.hash_table[i] {
                        let absolute_position = i as u32 + self.lower_bound;
                        if absolute_position >= new_lower_bound && absolute_position < new_upper_bound {
                            new_hash_table[(absolute_position - new_lower_bound) as usize] = Some(item.clone());
                        } else {
                            // TODO: Handle items outside the new bounds, e.g., send to another node
                            println!("forgotten... todo remap send to peer");
                        }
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

This Rust implementation mirrors the behavior of the C code while adhering to Rust's safety guarantees and idioms. The `HASHTABLE` struct and its methods are designed to handle dynamic resizing and migration of data when the hash table is reinitialized. The `assert!` macros are used to ensure that operations are performed on an initialized table and within valid bounds, similar to the C code's assertions.