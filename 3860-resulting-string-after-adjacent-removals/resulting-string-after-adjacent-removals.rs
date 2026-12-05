impl Solution {
    pub fn resulting_string(s: String) -> String {
        let mut stack: Vec<char> = vec![];
        for v in s.chars() {
            if let Some(last) = stack.get(stack.len() - 1) {
                let diff = (v as i32 - *last as i32).abs();
                if diff == 1 || diff == 25 {
                    stack.pop();
                } else {
                    stack.push(v);
                }
            } else {
                stack.push(v);
            }
        }
        stack.into_iter().collect()
    }
}