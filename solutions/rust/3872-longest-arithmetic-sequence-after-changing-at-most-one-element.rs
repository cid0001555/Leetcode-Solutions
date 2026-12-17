impl Solution {
    pub fn longest_arithmetic(nums: Vec<i32>) -> i32 {
        let n = nums.len();

        // pre[i]: (length, common difference)
        let mut pre = vec![[0i32; 2]; n];
        let mut suf = vec![[0i32; 2]; n];

        pre[0] = [1, 0];
        let mut ans = 1i32;

        for i in 1..n {
            let d = nums[i] - nums[i - 1];

            if i > 1 && pre[i - 1][1] == d {
                pre[i] = [pre[i - 1][0] + 1, d];
            } else {
                pre[i] = [2, d];
            }

            ans = ans.max(pre[i][0]);
        }

        if ans == n as i32 {
            return n as i32;
        }

        ans += 1;

        suf[n - 1] = [1, 0];

        for i in (0..n - 1).rev() {
            let d = nums[i + 1] - nums[i];

            if i < n - 2 && suf[i + 1][1] == d {
                suf[i] = [suf[i + 1][0] + 1, d];
            } else {
                suf[i] = [2, d];
            }
        }

        for i in 1..n - 1 {
            let d = nums[i + 1] - nums[i - 1];

            if d % 2 != 0 {
                continue;
            }

            let diff = d / 2;

            if pre[i - 1][1] == diff {
                ans = ans.max(pre[i - 1][0] + 2);
            }

            if suf[i + 1][1] == diff {
                ans = ans.max(suf[i + 1][0] + 2);
            }

            if pre[i - 1][1] == diff && suf[i + 1][1] == diff {
                ans = ans.max(pre[i - 1][0] + suf[i + 1][0] + 1);
            }
        }

        ans
    }
}
