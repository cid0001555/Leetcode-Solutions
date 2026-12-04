impl Solution {
    pub fn first_matching_index(s: String) -> i32 {
        let bytes = s.as_bytes();
        let n = bytes.len();

        for i in 0..=(n / 2) {
            if bytes[i] == bytes[n - 1 - i] {
                return i as i32;
            }
        }

        -1
    }
}
