
impl Solution {
    pub fn nth_ugly_number(n: i32, a: i32, b: i32, c: i32) -> i32 {
        let (n, a, b, c) = (
            n as i64,
            a as i64,
            b as i64,
            c as i64,
        );

        let lcm_ab = lcm(a, b);
        let lcm_ac = lcm(a, c);
        let lcm_bc = lcm(b, c);
        let lcm_abc = lcm(lcm_ab, c);

        let count = |x: i64| {
            x / a + x / b + x / c
                - x / lcm_ab
                - x / lcm_ac
                - x / lcm_bc
                + x / lcm_abc
        };

        let mut left = 1;
        let mut right = n * a.min(b).min(c);

        while left < right {
            let mid = left + (right - left) / 2;

            if count(mid) < n {
                left = mid + 1;
            } else {
                right = mid;
            }
        }

        left as i32
    }
}

fn gcd(mut a: i64, mut b: i64) -> i64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }

    a
}

fn lcm(a: i64, b: i64) -> i64 {
    (a / gcd(a, b)) * b
}
