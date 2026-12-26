impl Solution {
    pub fn toggle_light_bulbs(bulbs: Vec<i32>) -> Vec<i32> {
        let mut state: u128 = 0;
        for b in bulbs {
            state ^= 1u128 << b;
        }
        let mut ans = Vec::with_capacity(state.count_ones() as usize);
        while state != 0 {
            ans.push(state.trailing_zeros() as i32);
            state &= state - 1;
        }
        ans
    }
}
