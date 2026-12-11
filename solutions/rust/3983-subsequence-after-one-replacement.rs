impl Solution {
    pub fn can_make_subsequence(s: String, t: String) -> bool {
        let s = s.as_bytes();
        let t = t.as_bytes();
        if s.len() > t.len() {
            return false;
        }
        let (mut exact, mut changed) = (0, 0);
        for &ch in t {
            if changed == s.len() {
                return true;
            }
            if s[changed] == ch {changed += 1;}
            changed = changed.max(exact + 1);
            if s[exact] == ch {exact += 1;}
        }
    changed == s.len()
    }
}
