impl Solution {
    pub fn flip_lights(n: i32, presses: i32) -> i32 {
        if presses == 0 {
            return 1;
        }
        match n {
            1 => 2,
            2 => if presses == 1 { 3 } else { 4 },
            _ => match presses {
                1 => 4,
                2 => 7,
                _ => 8,
            },
        }
    }
}
