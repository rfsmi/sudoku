use crate::{bits::Bits, deduction::Deduction};

#[derive(Clone, Copy)]
enum Kind {
    Rows,
    Cols,
    Boxes,
}

use Kind::*;

#[derive(Clone, Copy)]
pub struct GroupSet {
    group: [Bits; 9],
    kind: Kind,
}

impl GroupSet {
    pub fn new_rows() -> Self {
        Self {
            group: [(0..9).collect(); 9],
            kind: Rows,
        }
    }

    pub fn new_cols() -> Self {
        Self {
            group: [(0..9).collect(); 9],
            kind: Cols,
        }
    }

    pub fn new_boxes() -> Self {
        Self {
            group: [(0..9).collect(); 9],
            kind: Boxes,
        }
    }

    pub fn remove(&mut self, p: (u8, u8)) -> Deduction<(u8, u8)> {
        let index = self.index(p);
        let group = &mut self.group[index.g as usize];
        group.clear(index.i);
        group.deduce().map(|i| Index { i, ..index }.into())
    }
}

struct Index {
    g: u8,
    i: u8,
    kind: Kind,
}

impl GroupSet {
    fn index(&self, (y, x): (u8, u8)) -> Index {
        let kind = self.kind;
        let (g, i) = match kind {
            Rows => (y, x),
            Cols => (x, y),
            Boxes => (y / 3 * 3 + x / 3, (y % 3) * 3 + x % 3),
        };
        Index { g, i, kind }
    }
}

impl From<Index> for (u8, u8) {
    fn from(value: Index) -> Self {
        let Index { g, i, kind } = value;
        match kind {
            Rows => (g as u8, i),
            Cols => (i, g as u8),
            Boxes => (g / 3 * 3 + i / 3, (g % 3) * 3 + i % 3),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::points;
    use itertools::Itertools;

    #[test]
    fn test_group_sets() {
        pub fn points_box((y, x): (u8, u8)) -> impl Iterator<Item = (u8, u8)> {
            let ys = (y / 3 * 3..).take(3);
            let xs = (x / 3 * 3..).take(3);
            ys.cartesian_product(xs).filter(move |p| *p != (y, x))
        }

        for p1 in points::full() {
            for (mut group_set, points) in [
                (GroupSet::new_boxes(), points_box(p1).collect_vec()),
                (GroupSet::new_cols(), points::col(p1).collect_vec()),
                (GroupSet::new_rows(), points::row(p1).collect_vec()),
            ] {
                let [p2, ps @ ..] = &points[..] else { panic!() };
                for &p in ps {
                    assert_eq!(group_set.remove(p), Deduction::Uncertain);
                }
                assert_eq!(group_set.remove(*p2), Deduction::Certain(p1));
            }
        }
    }
}
