use std::iter::from_fn;

use crate::deduction::Deduction;

#[derive(Clone, Copy, PartialEq)]
pub struct Bits(u16);

impl Bits {
    #[inline]
    pub fn has(&self, n: u8) -> bool {
        self.0 & (1 << n) != 0
    }

    #[inline]
    pub fn iter_bits(mut self) -> impl Iterator<Item = u8> {
        from_fn(move || {
            self.0.checked_ilog2().map(|n| {
                self.clear(n as u8);
                n as u8
            })
        })
    }

    #[inline]
    pub fn clear(&mut self, n: u8) {
        self.0 &= !(1 << n);
    }
}

impl Bits {
    #[inline]
    pub fn deduce(&self) -> Deduction<u8> {
        match self.0.count_ones() {
            0 => Deduction::Inconsistent,
            1 => Deduction::Certain(self.0.ilog2() as u8),
            _ => Deduction::Uncertain,
        }
    }
}

impl FromIterator<u8> for Bits {
    fn from_iter<T: IntoIterator<Item = u8>>(iter: T) -> Self {
        let mut result = Bits(0);
        for n in iter {
            result.0 |= 1 << n;
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use itertools::equal;

    #[test]
    fn test_bits_iter() {
        assert!(equal(
            (1..=9).collect::<Bits>().iter_bits(),
            [9, 8, 7, 6, 5, 4, 3, 2, 1]
        ));
    }

    #[test]
    fn test_bits_deduce() {
        let mut opt = (1..=9).collect::<Bits>();
        for n in opt.iter_bits() {
            assert_eq!(opt.deduce(), Deduction::Uncertain);
            if n != 3 {
                opt.clear(n);
            }
        }
        assert_eq!(opt.deduce(), Deduction::Certain(3));
    }
}
