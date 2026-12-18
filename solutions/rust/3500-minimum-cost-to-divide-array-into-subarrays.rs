use std::collections::VecDeque;

impl Solution {
    pub fn minimum_cost(nums: Vec<i32>, cost: Vec<i32>, k: i32) -> i64 {
        let total_cost: i64 = cost.iter().map(|&c| i64::from(c)).sum();
        let k = i64::from(k);
        let mut hull: VecDeque<(i64, i64)> = VecDeque::with_capacity(nums.len());
        let (mut prefix_nums, mut prefix_cost, mut dp) = (0i64, 0i64, 0i64);

        for (num, c) in nums.into_iter().zip(cost) {
            // Each segment start adds k to the multiplier of every remaining cost.
            let (m, b) = (-prefix_cost, dp + k * (total_cost - prefix_cost));
            while hull.len() >= 2 {
                let (m1, b1) = hull[hull.len() - 2];
                let (m2, b2) = hull[hull.len() - 1];
                if (b2 - b1) * (m2 - m) < (b - b2) * (m1 - m2) {
                    break;
                }
                hull.pop_back();
            }
            hull.push_back((m, b));

            prefix_nums += i64::from(num);
            prefix_cost += i64::from(c);
            let value = |(slope, intercept): (i64, i64)| slope * prefix_nums + intercept;
            while hull.len() >= 2 && value(hull[1]) <= value(hull[0]) {
                hull.pop_front();
            }
            dp = prefix_nums * prefix_cost + value(hull[0]);
        }

        dp
    }
}
