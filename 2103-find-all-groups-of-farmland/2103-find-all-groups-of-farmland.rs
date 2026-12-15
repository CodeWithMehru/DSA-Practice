impl Solution {
    pub fn find_farmland(land: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let m = land.len();
        let n = land[0].len();
        let mut ans = Vec::new();

        for r in 0..m {
            for c in 0..n {
                if land[r][c] == 1
                    && (r == 0 || land[r - 1][c] == 0)
                    && (c == 0 || land[r][c - 1] == 0)
                {
                    let mut r2 = r;
                    while r2 + 1 < m && land[r2 + 1][c] == 1 {
                        r2 += 1;
                    }

                    let mut c2 = c;
                    while c2 + 1 < n && land[r][c2 + 1] == 1 {
                        c2 += 1;
                    }

                    ans.push(vec![r as i32, c as i32, r2 as i32, c2 as i32]);
                }
            }
        }

        ans
    }
}