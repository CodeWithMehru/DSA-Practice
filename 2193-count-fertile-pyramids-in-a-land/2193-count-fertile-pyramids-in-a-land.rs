impl Solution {
    pub fn count_pyramids(mut grid: Vec<Vec<i32>>) -> i32 {
        fn count(grid: &[Vec<i32>]) -> i32 {
            let m = grid.len();
            let n = grid[0].len();
            let mut prev = grid[m - 1].clone();
            let mut ans = 0;

            for i in (0..m - 1).rev() {
                let mut curr = grid[i].clone();
                for j in 1..n - 1 {
                    if curr[j] == 1 {
                        curr[j] = 1 + prev[j - 1].min(prev[j]).min(prev[j + 1]);
                        ans += curr[j] - 1;
                    }
                }
                prev = curr;
            }

            ans
        }

        let upright = count(&grid);
        grid.reverse();
        upright + count(&grid)
    }
}