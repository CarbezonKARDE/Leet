impl Solution {
    pub fn sub_array_ranges(nums: Vec<i32>) -> i64 {
        let mut ans = 0_i64;
        for (l, &first) in nums.iter().enumerate() {
            let (mut lo, mut hi) = (first, first);
            for &x in &nums[l + 1..] {
                lo = lo.min(x);
                hi = hi.max(x);
                ans += i64::from(hi) - i64::from(lo);
            }
        }
        ans
    }
}
