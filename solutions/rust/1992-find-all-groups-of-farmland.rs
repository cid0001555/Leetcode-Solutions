impl Solution {
    pub fn find_farmland(land: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let rows = land.len();
        let cols = land[0].len();
        let mut groups = Vec::new();

        for r in 0..rows {
            for c in 0..cols {
                if land[r][c] == 0
                    || (c > 0 && land[r][c - 1] == 1)
                    || (r > 0 && land[r - 1][c] == 1)
                {
                    continue;
                }

                let mut right = c;
                while right + 1 < cols && land[r][right + 1] == 1 {
                    right += 1;
                }

                let mut bottom = r;
                while bottom + 1 < rows && land[bottom + 1][c] == 1 {
                    bottom += 1;
                }

                groups.push(vec![r as i32, c as i32, bottom as i32, right as i32]);
            }
        }

        groups
    }
}
