impl Solution {
    pub fn min_deletion(s: String, k: i32) -> i32 {
        let mut freq = [0_i32; 26];
        for b in s.bytes() {
            freq[(b - b'a') as usize] += 1;
        }
        freq.sort_unstable();
        freq[..26usize.saturating_sub(k as usize)].iter().sum()
    }
}
