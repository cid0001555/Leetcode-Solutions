use std::cmp::{min, Reverse, max, Ordering};
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};
use std::ffi::FromVecWithNulError;
use std::hash::{Hash, Hasher};
use std::time::Instant;

impl Solution {
    pub fn calc_profile(n: i32, ingress: Vec<usize>, edges: &HashMap<usize, HashSet<usize>>,
                        score: &Vec<i32>, mask: i32, cache: &mut HashMap<i32, i32>) -> i32 {
        if mask == 0 {
            return 0;
        }

        if cache.contains_key(&mask) {
            return *cache.get(&mask).unwrap();
        }

        let mut answer = 0;
        let step = n - mask.count_ones() as i32 + 1;

        let mut nodes: Vec<usize> = Vec::new();
        for i in 0..ingress.len() {
            if ingress[i] == 0 && (1 << i) & mask > 0 {
                nodes.push(i);
            }
        }

        if nodes.len() == mask.count_ones() as usize {
            let mut available_scores: Vec<i32> = Vec::new();
            for i in 0..nodes.len() {
                available_scores.push(score[nodes[i]]);
            }
            available_scores.sort_unstable();
            for i in 0..nodes.len() {
                answer += available_scores[i] * (step + i as i32);
            }
            return answer;
        }

        for node in nodes {
            let mut next_ingress = ingress.clone();
            if edges.contains_key(&node) {
                for dest in edges.get(&node).unwrap() {
                    next_ingress[*dest] -= 1;
                }
            }
            let next_mask = mask ^ (1 << node);
            let local_answer = step * score[node] + Self::calc_profile(n, next_ingress, edges, score, next_mask, cache);
            answer = max(answer, local_answer);
        }

        cache.insert(mask, answer);
        answer
    }

    pub fn max_profit(n: i32, edges: Vec<Vec<i32>>, score: Vec<i32>) -> i32 {
        let mut ingress = vec![0; n as usize];
        let mut processed_edges: HashMap<usize, HashSet<usize>> = HashMap::new();

        for edge in edges {
            processed_edges.entry(edge[0] as usize).or_default().insert(edge[1] as usize);
            ingress[edge[1] as usize] += 1;
        }

        let mask = (1 << n) - 1;
        let mut cache: HashMap<i32, i32> = HashMap::new();
        let answer = Self::calc_profile(n, ingress, &processed_edges, &score, mask, &mut cache);
        answer
    }
}
