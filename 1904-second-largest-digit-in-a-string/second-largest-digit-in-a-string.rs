impl Solution {
    pub fn second_highest(s: String) -> i32 {
        let mut highest = -1;
        let mut second_highest = -1;
        for c in s.chars() {
            if let Some(num)  = c.to_digit(10).map(|a| a as i32) {
                if num > highest {
                    second_highest = highest;
                    highest = num;
                } else if num != highest && num > second_highest {
                    second_highest = num;
                }
            }
        }
        second_highest
    }
}