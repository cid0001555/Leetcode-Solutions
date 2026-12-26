use std::collections::BTreeMap;

impl Solution {
    pub fn toggle_light_bulbs(bulbs: Vec<i32>) -> Vec<i32> {
        let mut cnt: BTreeMap<i32, i32> = BTreeMap::new();
        bulbs.iter().for_each(|b| { *cnt.entry(*b).or_insert(0) += 1 });
        cnt.iter().filter_map(|(k, v)| (v % 2 == 1).then_some(*k)).collect()
    }
}
