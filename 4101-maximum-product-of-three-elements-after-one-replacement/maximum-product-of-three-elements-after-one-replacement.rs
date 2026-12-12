const REPLACEMENT: i64 = 10i64.pow(5);

impl Solution {
    pub fn max_product(nums: Vec<i32>) -> i64 {
        let mut min_1 = i64::MAX;
        let mut min_2 = i64::MAX;
        let mut max_1 = i64::MIN;
        let mut max_2 = i64::MIN;
        for &_val in nums.iter() {
            let val = _val as i64;
            if val < min_1 {
                min_2 = min_1;
                min_1 = val;
            } else if val < min_2 {
                min_2 = val
            }
            if val > max_1 {
                max_2 = max_1;
                max_1 = val;
            } else if val > max_2 {
                max_2 = val
            }
        }
        min_1 = min_1.abs();
        min_2 = min_2.abs();
        (min_1 * min_2 * REPLACEMENT).max(min_1 * max_1 * REPLACEMENT).max(max_1 * max_2 * REPLACEMENT)
    }
}