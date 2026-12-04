impl Solution {
    pub fn first_matching_index(mut s: String) -> i32 {
        let mut chars = s.chars();
        let mut i = 0;

        loop {
            match (chars.next(), chars.next_back()) {
                (Some(front), Some(back)) => {
                    if front == back {
                        return i;
                    }
                    i += 1;
                }
                (Some(middle), None) => {
                    return i;
                }
                _ => return -1,
            }
        }
    }
}