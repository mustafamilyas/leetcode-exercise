use std::collections::HashMap;

impl Solution {
    pub fn kth_distinct(arr: Vec<String>, k: i32) -> String {
        let mut counter: HashMap<String, i32> = HashMap::new();
        let mut unique_keys: Vec<String> = vec![];

        for c in arr.iter() {
            let count = counter.entry(c.clone()).or_insert_with(|| {
                unique_keys.push(c.clone());
                0
            });
            *count += 1;
        }
        let mut i = 1;
        for c in unique_keys.iter() {
            if let Some(count) = counter.get(c) {
                if *count > 1 {
                    continue;
                }
                if i == k {
                    return c.into();
                }
                i += 1;
            }
        }
        "".into()        
    }
}