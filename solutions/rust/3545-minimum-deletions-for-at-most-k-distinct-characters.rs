impl Solution {
    pub fn min_deletion(s: String, k: i32) -> i32 {
        let mut frequency = [0usize; 26];
        for byte in s.bytes() {
            frequency[(byte - b'a') as usize] += 1;
        }

        let mut buckets = [0; 17];
        let mut distinct = 0;
        for count in frequency {
            if count > 0 {
                buckets[count] += 1;
                distinct += 1;
            }
        }

        let mut remaining = distinct - k;
        let mut deletions = 0;
        for count in 1..=s.len() {
            if remaining <= 0 {
                break;
            }
            let remove = remaining.min(buckets[count]);
            deletions += remove * count as i32;
            remaining -= remove;
        }
        deletions
    }
}
