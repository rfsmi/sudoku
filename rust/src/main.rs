mod bits;
mod deduction;
mod group_set;
mod points;
mod state;

use crate::state::State;
use std::{str::FromStr, time::SystemTime};

fn main() {
    let puzzles = include_str!("../../puzzles.txt");
    for (i, line) in puzzles.lines().enumerate() {
        let init = State::from_str(line).unwrap();
        let start = SystemTime::now();
        let solution = init.solution().unwrap();
        let duration = SystemTime::now().duration_since(start).unwrap();
        assert!(solution.is_solved());
        println!("{i:<2}: {:.4}", duration.as_secs_f32());
    }
}
