impl Solution {
    pub fn traffic_signal(timer: i32) -> String {
        if timer == 0 {
            "Green".into()
        } else if timer == 30 {
            "Orange".into()
        } else if timer > 30 && timer <= 90 {
            "Red".into()
        } else {
            "Invalid".into()
        }
    }
}