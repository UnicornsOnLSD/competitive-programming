use std::collections::HashMap;

struct Solution {}

impl Solution {
    pub fn climb_stairs(n: i32) -> i32 {
        Solution::step(n, 0, 0, &mut HashMap::new())
    }

    fn step(
        n: i32,
        taken: i32,
        current_step: i32,
        cache: &mut HashMap<(i32, i32, i32), i32>,
    ) -> i32 {
        if let Some(steps) = cache.get(&(n, taken, current_step)) {
            *steps
        } else if current_step > n {
            0
        } else if current_step == n {
            1
        } else {
            let one_step = Solution::step(n, taken + 1, current_step + 1, cache);
            let two_step = Solution::step(n, taken + 1, current_step + 2, cache);

            cache.insert((n, taken + 1, current_step + 1), one_step);
            cache.insert((n, taken + 1, current_step + 2), two_step);

            one_step + two_step
        }
    }
}

fn main() {
    for i in 1..45 {
        println!("{}", Solution::climb_stairs(i));
    }
}
