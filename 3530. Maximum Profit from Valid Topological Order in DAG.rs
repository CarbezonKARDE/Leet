impl Solution {
    pub fn max_profit(n: i32, edges: Vec<Vec<i32>>, score: Vec<i32>) -> i32 {
        let n = n as usize;
        let mut pre = vec![0usize; n];
        let mut succ = vec![0usize; n];
        for edge in edges {
            let (u, v) = (edge[0] as usize, edge[1] as usize);
            pre[v] |= 1 << u;
            succ[u] |= 1 << v;
        }

        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by_key(|&u| score[u]);
        for (i, &u) in order.iter().enumerate() {
            for &v in &order[i + 1..] {
                if (pre[u] & !pre[v]) == 0 && (succ[v] & !succ[u]) == 0 {
                    pre[v] |= 1 << u;
                    succ[u] |= 1 << v;
                }
            }
        }

        fn dp(mask: usize, pre: &[usize], score: &[i32], memo: &mut [i32]) -> i32 {
            if memo[mask] != -1 {
                return memo[mask];
            }

            let position = score.len() as i32 - mask.count_ones() as i32 + 1;
            let mut best = 0;
            let mut candidates = mask;
            while candidates != 0 {
                let u = candidates.trailing_zeros() as usize;
                candidates &= candidates - 1;
                if pre[u] & mask != 0 {
                    continue;
                }

                let rest = dp(mask ^ (1 << u), pre, score, memo);
                best = best.max(score[u] * position + rest);
            }

            memo[mask] = best;
            best
        }

        let mut memo = vec![-1; 1 << n];
        memo[0] = 0;
        dp((1 << n) - 1, &pre, &score, &mut memo)
    }
}
