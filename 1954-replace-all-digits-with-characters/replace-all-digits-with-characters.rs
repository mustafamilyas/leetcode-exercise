impl Solution {
    pub fn replace_digits(s: String) -> String {
        let mut shifted: Option<u32> = None;
        let mut cur_charcode: Option<u32> = None;
        let mut result = String::new();
        for v in s.chars() {
            let charcode = v as u32;
            if charcode >= 97 {
                if let (Some(prev_charcode), Some(prev_shifted)) = (cur_charcode, shifted) {
                    result.push(char::from_u32(prev_charcode + prev_shifted).unwrap());
                }
                result.push(v);
                cur_charcode = Some(charcode);
                shifted = None;
            } else {
                if let Some(prev_shifted) = shifted {
                    shifted = Some(prev_shifted * 10 + charcode - 48);
                } else {
                    shifted = Some(charcode - 48);
                }
            }
        }

        if let (Some(prev_charcode), Some(prev_shifted)) = (cur_charcode, shifted) {
            result.push(char::from_u32(prev_charcode + prev_shifted).unwrap());
        }

        result
    }
}