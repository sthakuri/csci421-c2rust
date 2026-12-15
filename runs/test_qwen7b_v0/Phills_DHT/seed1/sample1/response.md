### FILE: src/dht.rs
```rust
pub mod dht {
    use std::sync::{Arc, Mutex};
    use std::collections::VecDeque;
    
    pub struct HASHTABLE<T> {
        pub hash_table: Arc<Mutex<Vec<Option<T>>>>, 
        pub lower_bound: u32, 
        pub higher_bound: u32,
    }

    impl <T> HASHTABLE<T> {
        pub fn dht_init() -> Self {
            let hash_table = Arc::new(Mutex::new(VecDeque::new()));
            Self {
                hash_table,
                lower_bound: 0,
                higher_bound: 0,
            }
        }

        pub fn dht_is_initialised(&self) -> bool {
            !self.hash_table.lock().unwrap().is_empty()
        }

        pub fn dht_init_table(&mut self, new_lower_bound: u32, new_upper_bound: u32, migrate: bool) -> bool {
            assert!(new_upper_bound > new_lower_bound);

            let mut new_hash_table = vec![None; (new_upper_bound - new_lower_bound) as usize];
            
            if migrate {
                self.migrate_data(&mut new_hash_table, new_lower_bound);
            }

            *self.hash_table.lock().unwrap() = new_hash_table.into();
            self.lower_bound = new_lower_bound;
            self.higher_bound = new_upper_bound;

            true
        }

        pub fn dht_get_lower_bound(&self) -> u32 {
            assert!(self.dht_is_initialised());
            self.lower_bound
        }

        pub fn dht_get_upper_bound(&self) -> u32 {
            assert!(self.dht_is_initialised());
            self.higher_bound
        }

        pub fn dht_get_size(&self) -> u32 {
            assert!(self.dht_is_initialised());
            self.higher_bound - self.lower_bound
        }

        pub fn dht_read(&self, location: u32) -> Option<&Option<T>> {
            assert!(self.dht_is_initialised());
            assert!(location >= self.lower_bound);
            assert!(location < self.higher_bound);
            
            let index = (location - self.lower_bound) as usize;
            Some(&self.hash_table.lock().unwrap()[index])
        }

        pub fn dht_write(&mut self, location: u32, data: T) {
            assert!(self.dht_is_initialised());
            assert!(location >= self.lower_bound);
            assert!(location < self.higher_bound);

            let index = (location - self.lower_bound) as usize;
            self.hash_table.lock().unwrap()[index] = Some(data);
        }

        fn migrate_data(&self, new_hash_table: &mut [Option<T>], new_lower_bound: u32) {
            let current_hash_table = self.hash_table.lock().unwrap();
            for (i, item) in current_hash_table.iter().enumerate() {
                if let Some(item) = item {
                    let absolute_position = (i as u32 + self.lower_bound);
                    if absolute_position >= new_lower_bound && absolute_position < new_upper_bound {
                        let new_index = (absolute_position - new_lower_bound) as usize;
                        new_hash_table[new_index] = Some(item.clone());
                    } else {
                        // Handle unmigrated items as needed
                        println!("Forgotten... todo remap send to peer");
                    }
                }
            }
        }
    }
}
```