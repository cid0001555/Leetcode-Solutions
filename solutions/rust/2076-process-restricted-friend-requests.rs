use std::collections::HashMap;
impl Solution {
    pub fn friend_requests(
        n: i32,
        restrictions: Vec<Vec<i32>>,
        requests: Vec<Vec<i32>>,
    ) -> Vec<bool> {
        let n = n as usize;
        let mut node_to_clump: Vec<u32> = (0..n as u32).collect();
        // TODO: use bitvec instead of Vec<bool>
        let mut clumps: HashMap<u32, (Vec<bool>, Vec<u16>)> = HashMap::new();

        restrictions.iter().for_each(|v| {
            let &[this, other] = v.as_slice() else {
                unreachable!()
            };

            clumps
                .entry(this as u32)
                .or_insert_with(|| {
                    let mut members = vec![false; n];
                    members[this as usize] = true;
                    (members, Vec::new())
                })
                .1
                .push(other as u16);
            clumps
                .entry(other as u32)
                .or_insert_with(|| {
                    let mut members = vec![false; n];
                    members[other as usize] = true;
                    (members, Vec::new())
                })
                .1
                .push(this as u16);
        });

        requests
            .iter()
            .map(|r| {
                let &[left, right] = r.as_slice() else {
                    unreachable!()
                };
                let (left, right) = (left as usize, right as usize);
                let left_clump = node_to_clump[left];
                let right_clump = node_to_clump[right];

                if left_clump == right_clump {
                    return true;
                }

                if let (Some((_, left_restricted)), Some((right_members, _))) =
                    (clumps.get(&left_clump), clumps.get(&right_clump))
                    && left_restricted
                        .iter()
                        .any(|&node| right_members[node as usize])
                {
                    return false;
                }

                match (
                    clumps.contains_key(&left_clump),
                    clumps.contains_key(&right_clump),
                ) {
                    (false, false) => {
                        let mut members = vec![false; n];
                        members[left] = true;
                        members[right] = true;
                        node_to_clump[right] = left_clump;
                        clumps.insert(left_clump, (members, Vec::new()));
                    }
                    (true, false) => {
                        node_to_clump[right] = left_clump;
                        clumps.get_mut(&left_clump).unwrap().0[right] = true;
                    }
                    (false, true) => {
                        node_to_clump[left] = right_clump;
                        clumps.get_mut(&right_clump).unwrap().0[left] = true;
                    }
                    (true, true) => {
                        let (right_members, right_restricted) =
                            clumps.remove(&right_clump).unwrap();
                        let (left_members, left_restricted) = clumps.get_mut(&left_clump).unwrap();

                        right_members
                            .iter()
                            .zip(left_members.iter_mut())
                            .zip(node_to_clump.iter_mut())
                            .for_each(|((&right, left), clump_root)| {
                                if right {
                                    *left = true;
                                    *clump_root = left_clump;
                                }
                            });
                        left_restricted.extend(right_restricted);
                    }
                }
                true
            })
            .collect()
    }
}
