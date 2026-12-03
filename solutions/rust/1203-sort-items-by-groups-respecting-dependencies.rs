impl Solution {
    pub fn sort_items(n: i32, m: i32, group: Vec<i32>, before_items: Vec<Vec<i32>>) -> Vec<i32> {
        let n = n as usize;
        let mut group = group;
        let mut group_count = m as usize;

        for g in &mut group {
            if *g == -1 {
                *g = group_count as i32;
                group_count += 1;
            }
        }

        let mut members = vec![Vec::new(); group_count];
        let mut item_edges = vec![Vec::new(); n];
        let mut item_indegree = vec![0usize; n];
        let mut group_edges = vec![Vec::new(); group_count];
        let mut group_indegree = vec![0usize; group_count];

        for (item, prerequisites) in before_items.into_iter().enumerate() {
            let target_group = group[item] as usize;
            members[target_group].push(item);

            for prerequisite in prerequisites {
                let prerequisite = prerequisite as usize;
                let source_group = group[prerequisite] as usize;

                if source_group == target_group {
                    item_edges[prerequisite].push(item);
                    item_indegree[item] += 1;
                } else {
                    group_edges[source_group].push(target_group);
                    group_indegree[target_group] += 1;
                }
            }
        }

        let mut ready_groups = Vec::with_capacity(group_count);
        for g in 0..group_count {
            if group_indegree[g] == 0 {
                ready_groups.push(g);
            }
        }

        let mut result = Vec::with_capacity(n);
        let mut ready_items = Vec::new();

        while let Some(g) = ready_groups.pop() {
            ready_items.clear();
            for &item in &members[g] {
                if item_indegree[item] == 0 {
                    ready_items.push(item);
                }
            }

            let start = result.len();
            while let Some(item) = ready_items.pop() {
                result.push(item as i32);
                for &next in &item_edges[item] {
                    item_indegree[next] -= 1;
                    if item_indegree[next] == 0 {
                        ready_items.push(next);
                    }
                }
            }

            if result.len() - start != members[g].len() {
                return Vec::new();
            }

            for &next_group in &group_edges[g] {
                group_indegree[next_group] -= 1;
                if group_indegree[next_group] == 0 {
                    ready_groups.push(next_group);
                }
            }
        }

        if result.len() == n {
            result
        } else {
            Vec::new()
        }
    }
}
