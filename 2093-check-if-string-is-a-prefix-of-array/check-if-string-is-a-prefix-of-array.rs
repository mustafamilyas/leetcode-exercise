impl Solution {
    pub fn is_prefix_string(s: String, words: Vec<String>) -> bool {
        let mut i = 0usize;
        let s_chars: Vec<char> = s.chars().collect();
        for prefix in words.iter() {
            let prefix_chars: Vec<char> = prefix.chars().collect();
            let remaining = s_chars.len().saturating_sub(i);
            if remaining == 0 || remaining < prefix_chars.len() {
                break;
            }
            for v in prefix_chars {
                let Some(&cur_s) = s_chars.get(i) else {
                    return false;
                };
                if cur_s != v {
                    return false;
                } else {
                    i += 1;
                }
            }
        }
        s_chars.len().saturating_sub(i) == 0
    }
}