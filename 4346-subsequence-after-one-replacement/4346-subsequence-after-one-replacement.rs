impl Solution {
    pub fn can_make_subsequence(s: String, t: String) -> bool {
        let s = s.as_bytes();
        let t = t.as_bytes();
        let n = s.len();
        if n > t.len() {
            return false;
        }

        let mut a = 0;
        let mut b = 0;

        for &ch in t {
            let next_b = if b < n && ch == s[b] { b + 1 } else { b };
            b = (a + 1).max(next_b);
            if a < n && ch == s[a] {
                a += 1;
            }
        }

        b >= n
    }
}