impl Solution {
    pub fn possibly_equals(s1: String, s2: String) -> bool {
        fn dfs(
            i: usize,
            j: usize,
            diff: i32,
            s1: &[u8],
            s2: &[u8],
            vis: &mut [u64],
        ) -> bool {
            let n = s1.len();
            let m = s2.len();
            if i == n && j == m {
                return diff == 0;
            }
            if diff == 0 && (i == n || j == m) {
                return false;
            }

            let d = (diff + 1000) as usize;
            let vis_idx = (i * (m + 1) + j) * 32 + (d >> 6);
            let bit = 1_u64 << (d & 63);
            if (vis[vis_idx] & bit) != 0 {
                return false;
            }
            vis[vis_idx] |= bit;

            if diff == 0 && i < n && j < m && !s1[i].is_ascii_digit() && !s2[j].is_ascii_digit() {
                return s1[i] == s2[j] && dfs(i + 1, j + 1, 0, s1, s2, vis);
            }
            if diff <= 0 && i < n && s1[i].is_ascii_digit() {
                let mut k = i;
                let mut num = 0_i32;
                while k < n && s1[k].is_ascii_digit() {
                    num = num * 10 + (s1[k] - b'0') as i32;
                    if dfs(k + 1, j, diff + num, s1, s2, vis) {
                        return true;
                    }
                    k += 1;
                }
                return false;
            }
            if diff >= 0 && j < m && s2[j].is_ascii_digit() {
                let mut k = j;
                let mut num = 0_i32;
                while k < m && s2[k].is_ascii_digit() {
                    num = num * 10 + (s2[k] - b'0') as i32;
                    if dfs(i, k + 1, diff - num, s1, s2, vis) {
                        return true;
                    }
                    k += 1;
                }
                return false;
            }
            if diff < 0 && i < n {
                return dfs(i + 1, j, diff + 1, s1, s2, vis);
            }
            if diff > 0 && j < m {
                return dfs(i, j + 1, diff - 1, s1, s2, vis);
            }

            false
        }

        let s1 = s1.as_bytes();
        let s2 = s2.as_bytes();
        let mut vis = vec![0_u64; (s1.len() + 1) * (s2.len() + 1) * 32];
        dfs(0, 0, 0, s1, s2, &mut vis)
    }
}
