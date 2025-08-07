use crate::bits::{Bits, BitsCharacter};

#[derive(Clone, Copy)]
pub enum ValueGroupOptions {
    Row([[Bits; 9]; 9]),
    Col([[Bits; 9]; 9]),
    Box([[[Bits; 9]; 3]; 3]),
}

impl ValueGroupOptions {
    pub fn new_row_options() -> Self {
        Self::Row([[(0..9).collect(); 9]; 9])
    }

    pub fn new_col_options() -> Self {
        Self::Col([[(0..9).collect(); 9]; 9])
    }

    pub fn new_box_options() -> Self {
        Self::Box([[[(0..9).collect(); 9]; 3]; 3])
    }
}

#[derive(PartialEq, Debug)]
pub enum ValueGroupOptionsDisallow {
    Known((u8, u8)),
    Unknown,
    Inconsistent,
}

impl ValueGroupOptions {
    pub fn disallow(&mut self, (y, x): (u8, u8), n: u8) -> ValueGroupOptionsDisallow {
        use {BitsCharacter::*, ValueGroupOptions::*, ValueGroupOptionsDisallow::*};
        // What is this point's index within the group?
        let i = match self {
            Row(_) => x,
            Col(_) => y,
            Box(_) => {
                let (y, x) = (y % 3, x % 3);
                3 * y + x
            }
        };
        // Get the group.
        let bits = match self {
            Row(rows) => &mut rows[y as usize],
            Col(cols) => &mut cols[x as usize],
            Box(boxes) => &mut boxes[y as usize / 3][x as usize / 3],
        };
        // n is [1, 9], so its index is offset by -1.
        let bits = &mut bits[n as usize - 1];
        bits.discard(i);
        let i = match bits.characterise() {
            Empty => return Inconsistent,
            Multiple => return Unknown,
            Single(i) => i,
        };
        // Only a single cell has n, which one is it?
        let p = match self {
            Row(_) => (y, i),
            Col(_) => (i, x),
            Box(_) => {
                let (y, x) = (y / 3 * 3, x / 3 * 3);
                (y + i / 3, x + i % 3)
            }
        };
        Known(p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid;
    use itertools::Itertools;

    #[test]
    fn test_value_group_options() {
        pub fn grid_box((y, x): (u8, u8)) -> impl Iterator<Item = (u8, u8)> {
            let ys = (y / 3 * 3..).take(3);
            let xs = (x / 3 * 3..).take(3);
            ys.cartesian_product(xs).filter(move |p| *p != (y, x))
        }

        use ValueGroupOptionsDisallow::*;
        for p1 in grid::full() {
            for (mut box_options, group) in [
                (
                    ValueGroupOptions::new_box_options(),
                    grid_box(p1).collect_vec(),
                ),
                (
                    ValueGroupOptions::new_col_options(),
                    grid::col(p1).collect_vec(),
                ),
                (
                    ValueGroupOptions::new_row_options(),
                    grid::row(p1).collect_vec(),
                ),
            ] {
                let [first, rest @ ..] = &group[..] else {
                    panic!()
                };
                for &p in rest {
                    assert_eq!(box_options.disallow(p, 4), Unknown);
                }
                assert_eq!(box_options.disallow(*first, 4), Known(p1));
            }
        }
    }
}
