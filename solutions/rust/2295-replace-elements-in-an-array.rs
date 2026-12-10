use std::collections::HashMap;

impl Solution {
    pub fn array_change(mut nums: Vec<i32>, operations: Vec<Vec<i32>>) -> Vec<i32> {
        let mut pos: HashMap<i32, usize> = nums
            .iter()
            .enumerate()
            .map(|(i, &val)| (val, i))
            .collect();

        for op in operations {
            let idx = pos.remove(&op[0]).unwrap();
            nums[idx] = op[1];
            pos.insert(op[1], idx);
        }
        nums
    }
}
