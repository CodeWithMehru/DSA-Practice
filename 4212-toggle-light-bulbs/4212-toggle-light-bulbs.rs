impl Solution {
    pub fn toggle_light_bulbs(bulbs: Vec<i32>) -> Vec<i32> {
        let mut on = [false; 101];
        for b in bulbs {
            on[b as usize] = !on[b as usize];
        }
        (1..=100).filter(|&i| on[i as usize]).collect()
    }
}
