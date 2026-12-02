impl Solution {
    pub fn smallest_string_with_swaps(s: String, pairs: Vec<Vec<i32>>) -> String {
        if pairs.is_empty() {
            return s;
        }
        fn find(parent: &mut [i32], mut x: usize) -> usize {
            let mut root = x;
            while parent[root] >= 0 {
                root = parent[root] as usize;
            }
            while x != root {
                let next = parent[x] as usize;
                parent[x] = root as i32;
                x = next;
            }
            root
        }
        let n = s.len();
        let mut parent = vec![-1i32; n];
        for pair in pairs {
            let mut a = find(&mut parent, pair[0] as usize);
            let mut b = find(&mut parent, pair[1] as usize);
            if a != b {
                if parent[a] > parent[b] {
                    std::mem::swap(&mut a, &mut b);
                }
                parent[a] += parent[b];
                parent[b] = a as i32;
            }
        }
        let mut heads = vec![n; n];
        let mut next = vec![n; n];

        for i in (0..n).rev() {
            let root = find(&mut parent, i);
            next[i] = heads[root];
            heads[root] = i;
        }
        let mut bytes = s.into_bytes();
        for head in heads {
            if head == n || next[head] == n {
                continue;
            }
            let mut counts = [0usize; 26];
            let mut index = head;
            while index != n {
                counts[(bytes[index] - b'a') as usize] += 1;
                index = next[index];
            }
            let mut letter = 0;
            index = head;
            while index != n {
                while counts[letter] == 0 {
                    letter += 1;
                }
                bytes[index] = b'a' + letter as u8;
                counts[letter] -= 1;
                index = next[index];
            }
        }
        String::from_utf8(bytes).unwrap()
    }
}
