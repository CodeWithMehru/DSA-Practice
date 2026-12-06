use std::collections::HashMap;

impl Solution {
    pub fn valid_arrangement(pairs: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let mut adj: HashMap<i32, Vec<i32>> = HashMap::with_capacity(pairs.len());
        let mut deg: HashMap<i32, i32> = HashMap::with_capacity(pairs.len());

        for p in &pairs {
            let (u, v) = (p[0], p[1]);
            adj.entry(u).or_default().push(v);
            *deg.entry(u).or_default() += 1;
            *deg.entry(v).or_default() -= 1;
        }

        let mut start = pairs[0][0];
        for (&node, &d) in &deg {
            if d == 1 {
                start = node;
                break;
            }
        }

        let mut stack = vec![start];
        let mut path = Vec::with_capacity(pairs.len() + 1);

        while let Some(&curr) = stack.last() {
            if let Some(next) = adj.get_mut(&curr).and_then(|v| v.pop()) {
                stack.push(next);
            } else {
                path.push(stack.pop().unwrap());
            }
        }

        path.reverse();
        path.windows(2).map(|w| vec![w[0], w[1]]).collect()
    }
}