impl Solution {
    pub fn minimum_average_difference(nums: Vec<i32>) -> i32 {
        let total_sum: i64 = nums.iter().map(|&x| x as i64).sum();
        let mut running_sum: i64 = 0;
        let mut min_diff = i64::MAX;
        let mut min_diff_idx: i32 = 0;
        let n = nums.len();

        for i in 0..n {
            running_sum += nums[i] as i64;
            let left_count = (i + 1) as i64;
            let left_avg = running_sum / left_count;

            let right_count = (n - i - 1) as i64;
            let right_avg = if right_count == 0 {
                0
            } else {
                (total_sum - running_sum) / right_count
            };

            let diff = (left_avg - right_avg).abs();
            if diff < min_diff {
                min_diff = diff;
                min_diff_idx = i as i32;
            }
        }

        min_diff_idx
    }
}