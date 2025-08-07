mod bits;
mod deduction;
mod group_set;
mod points;
mod state;

use crate::state::State;
use std::{
    str::FromStr,
    time::{SystemTime, UNIX_EPOCH},
};

fn main() {
    let puzzles = include_str!("../../puzzles.txt");
    let time = || SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    for (i, line) in puzzles.lines().enumerate() {
        let init = State::from_str(line).unwrap();
        let start = time();
        let solution = init.solution().unwrap();
        let duration = time() - start;
        assert!(solution.is_solved());
        println!("{i:<2}: {:.3}", duration.as_secs_f32());
    }
}
