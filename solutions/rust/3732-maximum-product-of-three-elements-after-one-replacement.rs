impl Solution {
    pub fn max_product(nums: Vec<i32>) -> i64 {
        let mut a = 0i32;
        let mut b = 0i32;
        const lim: i32 = 100_000;

        for num in nums{
            let x = num.abs();

            let old_a = a;

            a = a.max(x);
            b = b.max(old_a.min(x));

            if b == lim{
                break;
            }
        }
        i64::from(a) * i64::from(b) * 100_000
        }
    }
