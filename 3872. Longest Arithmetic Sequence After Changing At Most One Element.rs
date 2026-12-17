impl Solution {
    pub fn longest_arithmetic(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        let mut left = vec![2u32; n];
        left[0] = 1;
        let mut best = 2u32;
        for i in 2..n {
            if nums[i] - nums[i - 1] == nums[i - 1] - nums[i - 2] {
                left[i] = left[i - 1] + 1;
            }
            best = best.max(left[i]);
        }
        if best == n as u32 {
            return n as i32;
        }
        let mut ans = best + 1;
        let mut right_len = 1u32;
        let mut right_diff = 0i32;
        for i in (1..(n - 1)).rev() {
            let gap = nums[i + 1] - nums[i - 1];
            if gap % 2 == 0 {
                let d = gap / 2;
                let l = if i >= 2
                    && nums[i - 1] - nums[i - 2] == d
                {
                    left[i - 1]
                } else {
                    1
                };
                let r = if right_len >= 2 && right_diff == d {
                    right_len
                } else {
                    1
                };
                ans = ans.max(l + r + 1);
            }
            let new_diff = nums[i + 1] - nums[i];
            if right_len == 1 || right_diff != new_diff {
                right_len = 2;
            } else {
                right_len += 1;
            }
            right_diff = new_diff;
        }
        ans as i32
    }
}
