const REPLACEMENT: i64 = 10i64.pow(5);

impl Solution {
    pub fn max_product(nums: Vec<i32>) -> i64 {
        let mut max_1 = i64::MIN;
        let mut max_2 = i64::MIN;
        for &_val in nums.iter() {
            let val = _val.abs() as i64;
            if val > max_1 {
                max_2 = max_1;
                max_1 = val;
            } else if val > max_2 {
                max_2 = val
            }
        }
        max_1 * max_2 * REPLACEMENT
    }
}