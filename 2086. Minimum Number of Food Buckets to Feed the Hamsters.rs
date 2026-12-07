impl Solution {
    pub fn minimum_buckets(hamsters: String) -> i32 {
        let b = hamsters.as_bytes();
        let n = b.len();
        let (mut buckets, mut i) = (0, 0);
        while i < n {
            if b[i] == b'H' {
                if i + 1 < n && b[i + 1] == b'.' {
                    buckets += 1;
                    i += 3;
                    continue;
                } else if i > 0 && b[i - 1] == b'.' {
                    buckets += 1;
                } else {
                    return -1;
                }
            }
            i += 1;
        }
        buckets
    }
}
