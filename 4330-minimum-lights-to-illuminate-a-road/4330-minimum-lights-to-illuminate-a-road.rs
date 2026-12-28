impl Solution {
    pub fn min_lights(lights: Vec<i32>) -> i32 {
        let n = lights.len();
        let mut diff = vec![0_i32; n + 1];

        for (i, &v) in lights.iter().enumerate() {
            if v > 0 {
                let v = v as usize;
                diff[i.saturating_sub(v)] += 1;
                diff[(i + v + 1).min(n)] -= 1;
            }
        }

        let mut active = 0_i32;
        let mut covered_until = 0_usize;
        let mut ans = 0_i32;

        for i in 0..n {
            active += diff[i];
            if i >= covered_until && active == 0 {
                ans += 1;
                covered_until = i + 3;
            }
        }

        ans
    }
}
