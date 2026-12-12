impl Solution {
    pub fn max_product(nums: Vec<i32>) -> i64 {
        let mut mx1 = 0_i64;
        let mut mx2 = 0_i64;

        for x in nums {
            let v = (x as i64).abs();
            if v > mx1 {
                mx2 = mx1;
                mx1 = v;
            } else if v > mx2 {
                mx2 = v;
            }
        }

        mx1 * mx2 * 100_000
    }
}