impl Solution {
    pub fn resulting_string(s: String) -> String {
        let mut stack: Vec<u8> = Vec::with_capacity(s.len());
        for b in s.bytes() {
            if let Some(&top) = stack.last() {
                let diff = (top as i16 - b as i16).abs();
                if diff == 1 || diff == 25 {
                    stack.pop();
                    continue;
                }
            }
            stack.push(b);
        }
        String::from_utf8(stack).unwrap()
    }
}