use std::collections::HashMap;

impl Solution {
    pub fn valid_arrangement(pairs: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let mut adj: HashMap<i32, Vec<i32>> = HashMap::new();
        let mut deg: HashMap<i32, i32> = HashMap::new();

        for pair in &pairs {
            let (u, v) = (pair[0], pair[1]);
            adj.entry(u).or_default().push(v);
            *deg.entry(u).or_default() += 1;
            *deg.entry(v).or_default() -= 1;
        }

        let start = deg
            .into_iter()
            .find(|&(_, d)| d == 1)
            .map(|(node, _)| node)
            .unwrap_or(pairs[0][0]);

        let mut stack = vec![start];
        let mut path = Vec::with_capacity(pairs.len() + 1);

        while let Some(&node) = stack.last() {
            if let Some(next) = adj.get_mut(&node).and_then(|v| v.pop()) {
                stack.push(next);
            } else {
                path.push(stack.pop().unwrap());
            }
        }

        path.reverse();
        path.windows(2).map(|w| vec![w[0], w[1]]).collect()
    }
}
