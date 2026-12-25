use std::{collections::HashSet, iter};

// Right to left
const BUTTONS: [u8; 4] = [0b111111, 0b101010, 0b010101, 0b001001];

impl Solution {
    pub fn flip_lights(n: i32, presses: i32) -> i32 {
        let presses = usize::try_from(presses).unwrap();
        let reduced_n = i32::min(n, 6);
        let all_lights_on = (1_u8 << reduced_n) - 1;
        let initial_states = iter::once(all_lights_on).collect::<HashSet<_>>();
        let reduced_buttons = BUTTONS.map(|button| button & all_lights_on);
        iter::successors(Some(initial_states), |prev_states| {
            let new_states = prev_states
                .iter()
                .flat_map(|state| reduced_buttons.iter().map(move |button| state ^ button))
                .collect();
            Some(new_states)
        })
        .nth(presses)
        .map(|states| i32::try_from(states.len()).unwrap())
        .unwrap()
    }
}
