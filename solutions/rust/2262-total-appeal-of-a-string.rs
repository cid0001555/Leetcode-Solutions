impl Solution {
  pub fn appeal_sum(s: String) -> i64 {
    let (mut res, mut prev, mut total) = (0i64, 0i64, 0i64);
    let mut cnt_c = [0i64; 26];

    for byte in s.as_bytes() {
      let idx = (byte - b'a') as usize;
      total += 1;
      prev += total - cnt_c[idx];
      cnt_c[idx] = total;
      res += prev;
    }

    res
  }
}
