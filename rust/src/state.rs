use crate::group_set::GroupSet;
use crate::points;
use crate::{bits::Bits, deduction::Deduction};
use std::{fmt::Display, str::FromStr};

use itertools::Itertools;

#[derive(Clone, Copy)]
pub struct State {
    opts: [[Bits; 9]; 9],
    group_option_sets: [[GroupSet; 3]; 9],
    total_opts: u32,
}

impl State {
    pub fn solution(mut self) -> Option<Self> {
        // Do some supposition.
        for _ in 0..3 {
            let state = self;
            for (p, n, child) in state.children() {
                if child.is_none() {
                    self = self.disallow(p, n)?;
                }
            }
        }
        // Maybe we're done already?
        if self.total_opts == 81 {
            return Some(self);
        }
        // Check the children for solutions; give precedence to those with fewer
        // options to reduce the search tree faster.
        self.children()
            .filter_map(|(.., c)| c)
            .sorted_by_key(|c| c.total_opts)
            .filter_map(State::solution)
            .next()
    }

    pub fn is_solved(&self) -> bool {
        points::full()
            .flat_map(|p1| points::neighbours(p1).map(move |p2| (p1, p2)))
            .all(|(p1, p2)| self.get_opts(p1) != self.get_opts(p2))
            && points::full().all(|p1| self.get_opts(p1).deduce().is_certain())
    }
}

impl State {
    #[must_use]
    fn disallow(mut self, p: (u8, u8), n: u8) -> Option<Self> {
        use Deduction::*;
        let mut stack = vec![(p, n)];
        while let Some((p, n)) = stack.pop() {
            if !self.get_opts(p).has(n) {
                continue; // (p, n) is already disallowed.
            }
            self.get_opts_mut(p).clear(n);
            self.total_opts -= 1;
            // Do we know anything about p now?
            match self.get_opts(p).deduce() {
                Inconsistent => return None, // No options remain for p.
                Uncertain => (),
                Certain(n) => {
                    // p must be n.
                    stack.extend(points::neighbours(p).map(|p| (p, n)));
                }
            }
            // What does disallowing (p, n) tell us about its neighbours?
            for group in &mut self.group_option_sets[n as usize - 1] {
                match group.remove(p) {
                    Inconsistent => return None,
                    Uncertain => (),
                    Certain(p) => stack.extend(points::neighbours(p).map(|p| (p, n))),
                }
            }
        }
        Some(self)
    }

    #[must_use]
    fn set(mut self, p: (u8, u8), n: u8) -> Option<Self> {
        let mut opts = *self.get_opts(p);
        opts.clear(n);
        for n in opts.iter_bits() {
            self = self.disallow(p, n)?;
        }
        Some(self)
    }

    fn children(&self) -> impl Iterator<Item = ((u8, u8), u8, Option<State>)> + '_ {
        points::full()
            .filter(|&p| self.get_opts(p).deduce() == Deduction::Uncertain)
            .flat_map(|p| self.get_opts(p).iter_bits().map(move |n| (p, n)))
            .map(|(p, n)| (p, n, self.set(p, n)))
    }

    #[inline]
    fn get_opts(&self, (y, x): (u8, u8)) -> &Bits {
        &self.opts[y as usize][x as usize]
    }

    #[inline]
    fn get_opts_mut(&mut self, (y, x): (u8, u8)) -> &mut Bits {
        &mut self.opts[y as usize][x as usize]
    }
}

impl Default for State {
    fn default() -> Self {
        Self {
            opts: [[(1..=9).collect(); 9]; 9],
            group_option_sets: [[
                GroupSet::new_rows(),
                GroupSet::new_cols(),
                GroupSet::new_boxes(),
            ]; 9],
            total_opts: 9u32.pow(3),
        }
    }
}

impl Display for State {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for y in 0..9 {
            if y > 0 && y % 3 == 0 {
                write!(f, "---+---+---\n")?;
            }
            for x in 0..9 {
                if x > 0 && x % 3 == 0 {
                    write!(f, "|")?;
                }
                match self.get_opts((y, x)).deduce() {
                    Deduction::Certain(n) => write!(f, "{n}")?,
                    _ => write!(f, ".")?,
                }
            }
            write!(f, "\n")?;
        }
        Ok(())
    }
}

impl FromStr for State {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut state = State::default();
        for (i, c) in s.chars().enumerate() {
            if c == '.' {
                continue;
            }
            let Some(n) = c.to_digit(10) else {
                return Err(format!("{c} is not a digit"));
            };
            state = state
                .set(((i / 9) as u8, (i % 9) as u8), n as u8)
                .ok_or(format!("Inconsistent problem string"))?;
        }
        Ok(state)
    }
}
