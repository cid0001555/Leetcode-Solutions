impl Solution {
    pub fn resulting_string(s: String) -> String {
        s.bytes().fold(String::with_capacity(s.len()), |mut result, b| {
            if result.as_bytes().last().is_some_and(|&l| matches!(b.abs_diff(l), 1 | 25)) {
                result.pop();
            } else {
                result.push(b as char);
            }
            result
        })
    }
}
