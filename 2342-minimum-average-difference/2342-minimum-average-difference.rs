impl Solution {
    pub fn minimum_average_difference(nums: Vec<i32>) -> i32 {
        let n = nums.len() as i64;
        let total: i64 = nums.iter().map(|&x| x as i64).sum();
        let mut left_sum = 0_i64;
        let mut min_diff = i64::MAX;
        let mut ans = 0;

        for (i, &num) in nums.iter().enumerate() {
            let idx = i as i64;
            left_sum += num as i64;
            let left_avg = left_sum / (idx + 1);
            let right_avg = (total - left_sum).checked_div(n - idx - 1).unwrap_or(0);
            let diff = (left_avg - right_avg).abs();

            if diff < min_diff {
                min_diff = diff;
                ans = i as i32;
                if min_diff == 0 {
                    break;
                }
            }
        }

        ans
    }
}