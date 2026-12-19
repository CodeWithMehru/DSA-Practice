impl Solution {
    pub fn is_prefix_string(s: String, words: Vec<String>) -> bool {
        let mut rest = s.as_str();
        for word in &words {
            if let Some(r) = rest.strip_prefix(word.as_str()) {
                rest = r;
                if rest.is_empty() {
                    return true;
                }
            } else {
                return false;
            }
        }
        false
    }
}
