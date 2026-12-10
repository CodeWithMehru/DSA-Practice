use std::collections::HashMap;

impl Solution {
    pub fn array_change(mut nums: Vec<i32>, operations: Vec<Vec<i32>>) -> Vec<i32> {
        let mut pos = HashMap::with_capacity(nums.len());
        for (i, &val) in nums.iter().enumerate() {
            pos.insert(val, i);
        }

        for op in operations {
            if let Some(idx) = pos.remove(&op[0]) {
                nums[idx] = op[1];
                pos.insert(op[1], idx);
            }
        }

        nums
    }
}