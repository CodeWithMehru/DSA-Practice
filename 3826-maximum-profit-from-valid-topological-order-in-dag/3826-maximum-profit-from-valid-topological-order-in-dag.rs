impl Solution {
    pub fn max_profit(n: i32, edges: Vec<Vec<i32>>, score: Vec<i32>) -> i32 {
        let n = n as usize;
        let mut need = vec![0_u32; n];
        let mut out = vec![0_u32; n];

        for e in edges {
            let u = e[0] as usize;
            let v = e[1] as usize;
            need[v] |= 1 << u;
            out[u] |= 1 << v;
        }

        let mut order: Vec<usize> = (0..n).collect();
        order.sort_unstable_by_key(|&u| (need[u], out[u], score[u]));
        let orig_need = need.clone();
        for w in order.windows(2) {
            let (a, b) = (w[0], w[1]);
            if orig_need[a] == orig_need[b] && out[a] == out[b] {
                need[b] |= 1 << a;
            }
        }

        let full = 1_usize << n;
        let all = (full - 1) as u32;
        let mut dp = vec![0_i32; full];
        let mut curr = vec![0_u32];
        let mut next = Vec::new();

        for pos in 1..=n as i32 {
            next.clear();
            for &mask in &curr {
                let cur = dp[mask as usize];
                let mut rem = all ^ mask;
                while rem != 0 {
                    let u = rem.trailing_zeros() as usize;
                    rem &= rem - 1;
                    if (mask & need[u]) == need[u] {
                        let nm = mask | (1 << u);
                        let val = cur + pos * score[u];
                        let slot = &mut dp[nm as usize];
                        if *slot == 0 {
                            next.push(nm);
                        }
                        if val > *slot {
                            *slot = val;
                        }
                    }
                }
            }
            std::mem::swap(&mut curr, &mut next);
        }

        dp[all as usize]
    }
}
