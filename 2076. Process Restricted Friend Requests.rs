impl Solution {
    pub fn friend_requests(n: i32, r: Vec<Vec<i32>>, q: Vec<Vec<i32>>) -> Vec<bool> {
        let mut u: Vec<_> = (0..n).collect();
        q.into_iter().map(|x| {
            let (a, b) = (u[x[0] as usize], u[x[1] as usize]);
            r.iter().all(|y| { let (c, d) = (u[y[0] as usize], u[y[1] as usize]); (a, b) != (c, d) && (a, b) != (d, c) })
                && { for v in &mut u { if *v == a { *v = b } } true }
        }).collect()
    }
}
