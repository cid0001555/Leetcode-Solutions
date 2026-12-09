impl Solution {
    pub fn match_replacement(s: String, sub: String, mappings: Vec<Vec<char>>) -> bool {
        let s = s.as_bytes();
        let sub = sub.as_bytes();
        let n = s.len();
        let m = sub.len();
        let mut mapping = std::collections::HashMap::<u8, std::collections::HashSet<u8>>::new();
        for p in &mappings {
            mapping.entry(p[0] as u8).or_default().insert(p[1] as u8);
        }
        for i in 0..n - m + 1 {
            for j in 0..m {
                if s[i + j] != sub[j] && !mapping.entry(sub[j]).or_default().contains(&s[i + j]) {
                    break;
                }
                if j == m - 1 {
                    return true;
                }
            }
        }
        false
    }
}
