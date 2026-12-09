impl Solution {
    pub fn match_replacement(s: String, sub: String, mappings: Vec<Vec<char>>) -> bool {
        let mut allowed = [[false; 128]; 128];
        for i in 0..128 {
            allowed[i][i] = true;
        }
        for pair in mappings {
            allowed[pair[0] as usize][pair[1] as usize] = true;
        }

        let s_bytes = s.as_bytes();
        let sub_bytes = sub.as_bytes();
        let n = s_bytes.len();
        let m = sub_bytes.len();

        for i in 0..=(n - m) {
            if (0..m).all(|j| allowed[sub_bytes[j] as usize][s_bytes[i + j] as usize]) {
                return true;
            }
        }

        false
    }
}