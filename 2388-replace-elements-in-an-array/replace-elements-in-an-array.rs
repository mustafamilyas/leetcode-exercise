use std::collections::HashMap;

impl Solution {
    pub fn array_change(mut nums: Vec<i32>, operations: Vec<Vec<i32>>) -> Vec<i32> {
        let mut val_to_idx: HashMap<i32, usize> = nums.iter()
            .copied()
            .enumerate()
            .map(|(idx, val)| (val, idx))
            .collect();
        for pair in operations.iter() {
            let [from, to]: [i32; 2] = pair.as_slice().try_into().unwrap();
            if let Some(&idx) = val_to_idx.get(&from) {
                val_to_idx.remove(&from);
                val_to_idx.insert(to, idx);
                nums[idx] = to;
            }
        }
        nums
    }
}