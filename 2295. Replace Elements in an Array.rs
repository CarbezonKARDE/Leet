use std::collections::HashMap;
impl Solution {
    pub fn array_change(mut nums: Vec<i32>, operations: Vec<Vec<i32>>) -> Vec<i32> {
        let mut repl: HashMap<i32, i32> = HashMap::with_capacity(operations.len());
        for op in operations.iter().rev() {
            let (old_val, new_val) = (op[0], op[1]);
            let target = *repl.get(&new_val).unwrap_or(&new_val);
            repl.insert(old_val, target);
        }
        for x in nums.iter_mut() {
            if let Some(&target) = repl.get(&*x) {
                *x = target;
            }
        }
        nums
    }
}
