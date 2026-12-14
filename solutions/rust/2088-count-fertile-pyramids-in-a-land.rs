impl Solution {
    pub fn count_pyramids(grid: Vec<Vec<i32>>) -> i32 {
        fn count_inverse_pyramids<'a>(grid: impl Iterator<Item = &'a Vec<i32>>, m: usize) -> i32 {
            let mut count = 0;

            let mut prev = vec![0; m + 2];
            let mut cur = vec![0; m + 2];

            for row in grid {
                for (j, &val) in row.iter().enumerate() {
                    if val == 1 {
                        let height = prev[j].min(prev[j + 1]).min(prev[j + 2]);
                        cur[j + 1] = height + 1;
                        count += height;
                    } else {
                        cur[j + 1] = 0;
                    }
                }

                (prev, cur) = (cur, prev);
            }

            count
        }

        let m = grid[0].len();
        count_inverse_pyramids(grid.iter(), m) + count_inverse_pyramids(grid.iter().rev(), m)
    }
}
