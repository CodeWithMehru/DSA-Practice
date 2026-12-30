use std::collections::HashMap;

impl Solution {
    pub fn kth_distinct(arr: Vec<String>, k: i32) -> String {
        let mut freq = HashMap::with_capacity(arr.len());
        for s in &arr {
            *freq.entry(s.as_str()).or_insert(0) += 1;
        }

        arr.iter()
            .filter(|s| freq[s.as_str()] == 1)
            .nth((k - 1) as usize)
            .cloned()
            .unwrap_or_default()
    }
}
