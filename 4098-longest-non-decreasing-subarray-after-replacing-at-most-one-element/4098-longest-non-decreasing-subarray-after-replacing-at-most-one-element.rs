impl Solution {
    pub fn longest_subarray(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        if n <= 2 {
            return n as i32;
        }

        let mut left = vec![1; n];
        for i in 1..n {
            if nums[i] >= nums[i - 1] {
                left[i] = left[i - 1] + 1;
            }
        }

        let mut right = vec![1; n];
        for i in (0..n - 1).rev() {
            if nums[i] <= nums[i + 1] {
                right[i] = right[i + 1] + 1;
            }
        }

        let mut ans = *left.iter().max().unwrap();
        ans = ans.max(right[1] + 1).max(left[n - 2] + 1);

        for i in 1..n - 1 {
            if nums[i - 1] <= nums[i + 1] {
                ans = ans.max(left[i - 1] + right[i + 1] + 1);
            } else {
                ans = ans.max(left[i - 1] + 1).max(right[i + 1] + 1);
            }
        }

        ans
    }
}