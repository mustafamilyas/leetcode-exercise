impl Solution {
    pub fn longest_string(x: i32, y: i32, z: i32) -> i32 {
        let mut count = x.min(y) * 2 + z;
        if x != y {
            count += 1;
        }
        count * 2
    }
}

/*
BB AB


*/