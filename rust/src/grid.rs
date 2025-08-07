use itertools::{chain, Itertools};

pub fn full() -> impl Iterator<Item = (u8, u8)> {
    (0..9).cartesian_product(0..9)
}

pub fn col((y, x): (u8, u8)) -> impl Iterator<Item = (u8, u8)> {
    (0..9).filter(move |y1| *y1 != y).map(move |y| (y, x))
}

pub fn row((y, x): (u8, u8)) -> impl Iterator<Item = (u8, u8)> {
    (0..9).filter(move |x1| *x1 != x).map(move |x| (y, x))
}

pub fn neighbours(p @ (y, x): (u8, u8)) -> impl Iterator<Item = (u8, u8)> {
    let ys = (y / 3 * 3..).take(3).filter(move |y1| *y1 != y);
    let xs = (x / 3 * 3..).take(3).filter(move |x1| *x1 != x);
    let semi_unit = ys.cartesian_product(xs);
    chain!(row(p), col(p), semi_unit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use itertools::{chain, Itertools};

    #[test]
    fn test_neighbours() {
        assert!(itertools::equal(
            row((0, 0)).sorted(),
            (1..9).map(|x| (0, x))
        ));
        assert!(itertools::equal(
            col((0, 0)).sorted(),
            (1..9).map(|y| (y, 0))
        ));
        assert!(itertools::equal(
            neighbours((0, 0)).sorted(),
            chain!(
                (1..9).map(|x| (0, x)), // .xxxxxxxx
                (0..3).map(|x| (1, x)), // xxx......
                (0..3).map(|x| (2, x)), // xxx......
                (3..9).map(|y| (y, 0)), // x........
            )
        ));
    }
}
