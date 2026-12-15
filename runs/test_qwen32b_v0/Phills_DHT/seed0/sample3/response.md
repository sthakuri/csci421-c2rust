### FILE: src/dht.rs
```rust
pub mod dht {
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
                let old_hash_table_size = self.dht_get_size() as usize;
                
                for i in 0..old_hash_table_size {
                    if let Some(item) = &self.hash_table[i] {
                        let absolute_position = i as u32 + self.lower_bound;
                        
                        if absolute_position >= new_lower_bound && absolute_position < new_upper_bound {
                            new_hash_table[(absolute_position - new_lower_bound) as usize] = Some(item.clone());
                        } else {
                            // TODO: Handle remapping to other nodes
                            println!("Forgotten... todo remap send to peer");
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
            
            let absolute_position = (location - self.lower_bound) as usize;
            &self.hash_table[absolute_position]
        }
        
        pub fn dht_write(&mut self, location: u32, data: T) {
            assert!(self.dht_is_initialised());
            assert!(location >= self.lower_bound);
            assert!(location < self.upper_bound);
            
            let absolute_position = (location - self.lower_bound) as usize;
            self.hash_table[absolute_position] = Some(data);
        }
    }
}
```

This Rust implementation mirrors the behavior of the provided C code while adhering to the constraints and idioms of safe Rust. It uses a `Vec<Option<T>>` to represent the hash table, which allows for dynamic resizing and optional values at each index. The methods provided match the C function signatures and behaviors, including assertions for preconditions and logic for migrating items when the table is resized.