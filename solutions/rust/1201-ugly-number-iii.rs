impl Solution {
    pub fn nth_ugly_number(n: i32, a: i32, b: i32, c: i32) -> i32 {
        fn gcd(a: i64, b: i64) -> i64 {
            if b == 0 { a } else { gcd(b, a % b) }
        }

        fn lcm(a: i64, b: i64) -> i64 {
            a * b / gcd(a, b)
        }

        let (n, a, b, c) = (n as i64, a as i64, b as i64, c as i64);

        let (lcm_ab, lcm_bc, lcm_ca) = (lcm(a, b), lcm(b, c), lcm(c, a));
        let lcm_abc = lcm(lcm_ab, c);

        let mut left = 1;
        let mut right = 2_000_000_000;

        while left < right {
            let mid = left + (right - left) / 2;

            let count = mid / a + mid / b + mid / c - mid / lcm_ab - mid / lcm_bc - mid / lcm_ca
                + mid / lcm_abc;

            if count > n {
                right = mid - 1;
            } else if count < n {
                left = mid + 1;
            } else {
                return (mid / a * a).max(mid / b * b).max(mid / c * c) as i32;
            }
        }

        left as i32
    }
}
