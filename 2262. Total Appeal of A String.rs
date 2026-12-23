impl Solution {
    pub fn appeal_sum(s: String) -> i64 {
        let mut last = [0i32; 32];
        let mut sum = 0i64;
        let n = s.len() as i32;
        for (i, ch) in s.bytes().enumerate() {
            let idx = (ch & 31) as usize;
            let pos = i as i32 + 1;
            sum += (pos - last[idx]) as i64
                * (n - pos + 1) as i64;
            last[idx] = pos;
        }
        sum
    }
}
