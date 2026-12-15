The error indicates that when you clone an item (`item.clone()`), it returns a reference (`&T`), but you need to store it without a reference (`Option<T>`).

To fix this, you should avoid cloning the item and instead store the item itself. If the item implements the `Copy` trait, you can simply copy it, otherwise, you'll have to manage ownership properly.

Assuming that `T` implements the `Clone` trait, I'll update the implementation accordingly:

### FILE: src/dht.rs
```rust
pub mod dht {
    use std::vec::Vec;
    use std::option::Option;

    pub struct HASHTABLE<T> {
        pub hash_table: Vec<Option<T>>,
        pub lower_bound: i32,
        pub higher_bound: i32,
    }

    impl <T: Clone> HASHTABLE<T> {
        pub fn dht_init() -> Self {
            HASHTABLE {
                hash_table: Vec::new(),
                lower_bound: 0,
                higher_bound: 0,
            }
        }

        pub fn dht_is_initialised(&self) -> bool {
            !self.hash_table.is_empty()
        }

        pub fn dht_init_table(&mut self, new_lower_bound: u32, new_upper_bound: u32, migrate: bool) -> bool {
            assert!(new_upper_bound > new_lower_bound);

            let new_hash_table_size = new_upper_bound - new_lower_bound;
            let mut new_hash_table = vec![None; new_hash_table_size as usize];

            if migrate {
                for i in 0..self.hash_table.len() {
                    if let Some(item) = &self.hash_table[i] {
                        let absolute_position = (i as u32 + self.lower_bound as u32) as usize;
                        if absolute_position >= new_lower_bound as usize && absolute_position < new_upper_bound as usize {
                            new_hash_table[absolute_position - new_lower_bound as usize] = Some(item.clone());
                        } else {
                            println!("forgotten... todo remap send to peer");
                        }
                    }
                }
            }

            if self.dht_is_initialised() {
                self.hash_table.clear();
            }

            self.hash_table = new_hash_table;
            self.lower_bound = new_lower_bound as i32;
            self.higher_bound = new_upper_bound as i32;

            true
        }

        pub fn dht_get_lower_bound(&self) -> u32 {
            assert!(self.dht_is_initialised());
            self.lower_bound as u32
        }

        pub fn dht_get_upper_bound(&self) -> u32 {
            assert!(self.dht_is_initialised());
            self.higher_bound as u32
        }

        pub fn dht_get_size(&self) -> u32 {
            assert!(self.dht_is_initialised());
            (self.higher_bound - self.lower_bound) as u32
        }

        pub fn dht_read(&self, location: u32) -> &Option<T> {
            assert!(self.dht_is_initialised());
            assert!(location >= self.lower_bound as u32);
            assert!(location < self.higher_bound as u32);
            
            &self.hash_table[(location - self.lower_bound as u32) as usize]
        }

        pub fn dht_write(&mut self, location: u32, data: T) {
            assert!(self.dht_is_initialised());
            assert!(location >= self.lower_bound as u32);
            assert!(location < self.higher_bound as u32);

            let absolute_position = (location - self.lower_bound as u32) as usize;
            self.hash_table[absolute_position] = Some(data);
        }
    }
}
```

This change ensures that items stored in the hash table are owned by the `HASHTABLE` struct, allowing you to store them directly without needing references.