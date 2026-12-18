impl Solution {
    pub fn minimum_cost(nums: Vec<i32>, cost: Vec<i32>, k: i32) -> i64 {
        let n = nums.len();
        let k = k as i64;
        let total_cost: i64 = cost.iter().map(|&v| v as i64).sum();
        let k_cost = k * total_cost;

        let mut hull: Vec<(i64, i64)> = Vec::with_capacity(n);
        hull.push((0, 0));
        let mut head = 0;

        let mut p = 0_i64;
        let mut c = 0_i64;
        let mut dp = 0_i64;

        for i in 0..n {
            p += nums[i] as i64;
            c += cost[i] as i64;
            let x = p + k;

            while head + 1 < hull.len()
                && hull[head + 1].1 - hull[head + 1].0 * x <= hull[head].1 - hull[head].0 * x
            {
                head += 1;
            }

            let (c_l, dp_l) = hull[head];
            dp = p * c + k_cost + dp_l - c_l * x;

            if i + 1 < n {
                while hull.len() - head >= 2 {
                    let (c1, b1) = hull[hull.len() - 2];
                    let (c2, b2) = hull[hull.len() - 1];
                    if (b2 - b1) as i128 * (c - c2) as i128
                        >= (dp - b2) as i128 * (c2 - c1) as i128
                    {
                        hull.pop();
                    } else {
                        break;
                    }
                }
                hull.push((c, dp));
            }
        }

        dp
    }
}
