impl Solution {
    pub fn longest_subarray(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        let mut ans = 1usize;
        let mut prev = 0usize;
        let mut s = 0usize;
        for i in 1..=n {
            if i == n || nums[i] < nums[i - 1] {
                let len = i - s;
                ans = ans.max(len);
                if prev > 0 {
                    let e = s - 1;
                    ans = ans.max(prev + 1).max(len + 1);
                    let merge = prev == 1
                        || len == 1
                        || nums[e - 1] <= nums[s]
                        || nums[e] <= nums[s + 1];
                    if merge {
                        ans = ans.max(prev + len);
                    }
                }
                prev = len;
                s = i;
            }
        }
        ans as i32
    }
}
