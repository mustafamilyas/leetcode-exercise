impl Solution {
    pub fn longest_string(x: i32, y: i32, z: i32) -> i32 {
        let alternate = x.min(y);
        let xr = x - alternate;
        let yr = y - alternate;
        let xyr = xr.max(yr);
        alternate * 4 + z * 2 + xyr.min(1) * 2
    }
}

/*
BB AB


*/