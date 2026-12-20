impl Solution {
    pub fn sub_array_ranges(nums: Vec<i32>) -> i64 {
        let n = nums.len();
        let mut stack: Vec<usize> = Vec::with_capacity(n);
        let mut ans = 0_i64;

        for right in 0..=n {
            while let Some(&mid) = stack.last() {
                if right == n || nums[mid] <= nums[right] {
                    stack.pop();
                    let left = stack.last().map_or(0, |&i| i + 1);
                    ans += nums[mid] as i64 * (mid + 1 - left) as i64 * (right - mid) as i64;
                } else {
                    break;
                }
            }
            stack.push(right);
        }

        stack.clear();

        for right in 0..=n {
            while let Some(&mid) = stack.last() {
                if right == n || nums[mid] >= nums[right] {
                    stack.pop();
                    let left = stack.last().map_or(0, |&i| i + 1);
                    ans -= nums[mid] as i64 * (mid + 1 - left) as i64 * (right - mid) as i64;
                } else {
                    break;
                }
            }
            stack.push(right);
        }

        ans
    }
}
