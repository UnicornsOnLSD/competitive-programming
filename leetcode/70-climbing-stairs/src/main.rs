struct Solution {}

impl Solution {
    pub fn climb_stairs(n: i32) -> i32 {
        Solution::step(n, 0, 0)
    }

    fn step(n: i32, taken: i32, current_step: i32) -> i32 {
        if current_step > n {
            0
        } else if current_step == n {
            1
        } else {
            Solution::step(n, taken + 1, current_step + 1)
                + Solution::step(n, taken + 1, current_step + 2)
        }
    }
}

fn main() {
    println!("{}", Solution::climb_stairs(2));
    println!("{}", Solution::climb_stairs(3));
    println!("{}", Solution::climb_stairs(45));
}
