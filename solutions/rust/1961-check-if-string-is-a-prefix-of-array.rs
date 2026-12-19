impl Solution {
    pub fn is_prefix_string(s: String, words: Vec<String>) -> bool {
        let mut sptr = 0;
        let ssize = s.len();
        let wsize = words.len();

        for i in 0..wsize {
            // Need ref, since words i borrowed
           let word = &words[i];
            for j in 0..word.len() {
                if sptr >= ssize || s.as_bytes()[sptr] != word.as_bytes()[j] {
                    return false;
                }
                sptr += 1;
            }
            if sptr == ssize {
                return true;
            }
        }

        false
    }
}
