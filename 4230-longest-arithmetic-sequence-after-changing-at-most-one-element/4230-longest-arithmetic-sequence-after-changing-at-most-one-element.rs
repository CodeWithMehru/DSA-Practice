impl Solution {
    pub fn longest_arithmetic(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        if n <= 3 {
            return n as i32;
        }

        let mut left = vec![2; n];
        left[0] = 1;
        for i in 2..n {
            if nums[i] - nums[i - 1] == nums[i - 1] - nums[i - 2] {
                left[i] = left[i - 1] + 1;
            }
        }

        let mut right = vec![2; n];
        right[n - 1] = 1;
        for i in (0..n - 2).rev() {
            if nums[i + 1] - nums[i] == nums[i + 2] - nums[i + 1] {
                right[i] = right[i + 1] + 1;
            }
        }

        let mut ans = *left.iter().max().unwrap();
        ans = ans.max(right[1] + 1).max(left[n - 2] + 1);

        for i in 1..n - 1 {
            ans = ans.max(left[i - 1] + 1).max(right[i + 1] + 1);
            let diff = nums[i + 1] - nums[i - 1];
            if diff % 2 == 0 {
                let d = diff / 2;
                let l_len = if i >= 2 && nums[i - 1] - nums[i - 2] == d {
                    left[i - 1]
                } else {
                    1
                };
                let r_len = if i + 2 < n && nums[i + 2] - nums[i + 1] == d {
                    right[i + 1]
                } else {
                    1
                };
                ans = ans.max(l_len + 1 + r_len);
            }
        }

        ans
    }
}
