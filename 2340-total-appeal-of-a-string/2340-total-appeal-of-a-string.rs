impl Solution {
    pub fn appeal_sum(s: String) -> i64 {
        let mut last = [0_i64; 26];
        let mut cur = 0_i64;
        let mut ans = 0_i64;

        for (i, b) in s.bytes().enumerate() {
            let idx = (b - b'a') as usize;
            let pos = i as i64 + 1;
            cur += pos - last[idx];
            last[idx] = pos;
            ans += cur;
        }

        ans
    }
}
