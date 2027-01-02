impl Solution {
    pub fn second_highest(s: String) -> i32 {
        let mut first = -1;
        let mut second = -1;

        for b in s.bytes() {
            if b.is_ascii_digit() {
                let d = (b - b'0') as i32;
                if d > first {
                    second = first;
                    first = d;
                } else if d < first && d > second {
                    second = d;
                }
            }
        }

        second
    }
}
