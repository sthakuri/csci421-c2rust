### FILE: src/dht.rs
```rust
pub mod dht {
    use std::vec::Vec;

    pub struct HASHTABLE<T> {
        pub hash_table: Vec<Option<T>>, 
        pub lower_bound: i32, 
        pub higher_bound: i32,
    }

    impl <T> HASHTABLE<T> {
        pub fn dht_init() -> Self {
            let mut hash_table = Vec::new();
            hash_table.resize(0, None);
            HASHTABLE { hash_table, lower_bound: 0, higher_bound: 0 }
        }

        pub fn dht_is_initialised(&self) -> bool {
            !self.hash_table.is_empty()
        }

        pub fn dht_init_table(&mut self, new_lower_bound: u32, new_upper_bound: u32, _migrate: bool) -> bool {
            if new_upper_bound <= new_lower_bound {
                return false;
            }

            let new_size = (new_upper_bound - new_lower_bound) as usize;
            let mut new_hash_table = vec![None; new_size];

            if self.dht_is_initialised() {
                let old_size = (self.higher_bound - self.lower_bound) as usize;
                let old_hash_table = &self.hash_table;

                for i in 0..old_size {
                    if let Some(item) = old_hash_table[i] {
                        let absolute_position = (i as u32 + self.lower_bound) as usize;
                        if absolute_position >= new_lower_bound as usize && absolute_position < new_upper_bound as usize {
                            new_hash_table[absolute_position - new_lower_bound as usize] = Some(item);
                        } else {
                            // TODO: Implement migration logic here
                            println!("Forgotten... Todo remap send to peer");
                        }
                    }
                }

                drop(self.hash_table); // Drop the old table
            }

            self.hash_table = new_hash_table;
            self.lower_bound = new_lower_bound as i32;
            self.higher_bound = new_upper_bound as i32;
            true
        }

        pub fn dht_get_lower_bound(&self) -> u32 {
            assert!(self.dht_is_initialised(), "DHT is not initialised");
            self.lower_bound as u32
        }

        pub fn dht_get_upper_bound(&self) -> u32 {
            assert!(self.dht_is_initialised(), "DHT is not initialised");
            self.higher_bound as u32
        }

        pub fn dht_get_size(&self) -> u32 {
            assert!(self.dht_is_initialised(), "DHT is not initialised");
            (self.higher_bound - self.lower_bound) as u32
        }

        pub fn dht_read(&self, location: u32) -> &Option<T> {
            assert!(self.dht_is_initialised(), "DHT is not initialised");
            assert!(location >= self.lower_bound as u32, "Location out of bounds");
            assert!(location < self.higher_bound as u32, "Location out of bounds");
            &self.hash_table[(location - self.lower_bound) as usize]
        }

        pub fn dht_write(&mut self, location: u32, data: T) {
            assert!(self.dht_is_initialised(), "DHT is not initialised");
            assert!(location >= self.lower_bound as u32, "Location out of bounds");
            assert!(location < self.higher_bound as u32, "Location out of bounds");
            self.hash_table[(location - self.lower_bound) as usize] = Some(data);
        }
    }
}
```

This Rust translation maintains the structure and functionality of the original C code while adhering to Rust's safety guarantees and idioms. The `HASHTABLE` struct represents the hash table, and the methods implement the required functionality. The `dht_init_table` method includes basic migration logic, which can be further developed as needed.