impl Solution {
    pub fn minimum_average_difference(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        let total_sum: i64 = nums.iter().map(|&x| x as i64).sum();

        let mut left_sum: i64 = 0;
        let mut mini = i64::MAX;
        let mut ans = 0;

        for i in 0..n {
            left_sum += nums[i] as i64;

            let right_sum = total_sum - left_sum;
            let left_avg = left_sum / (i + 1) as i64;
            let right_avg = if i < n - 1 {
                right_sum / (n - i - 1) as i64
            } else {
                0
            };

            let diff = (left_avg - right_avg).abs();

            if diff < mini {
                mini = diff;
                ans = i as i32;
            }
        }

        ans
    }
}
