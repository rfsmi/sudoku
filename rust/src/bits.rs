use std::iter::from_fn;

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
                self.discard(n as u8);
                n as u8
            })
        })
    }

    #[inline]
    pub fn discard(&mut self, n: u8) {
        self.0 &= !(1 << n);
    }
}

#[derive(PartialEq, Debug)]
pub enum BitsCharacter {
    Empty,
    Single(u8),
    Multiple,
}

impl Bits {
    #[inline]
    pub fn characterise(&self) -> BitsCharacter {
        use BitsCharacter::*;
        match self.0.count_ones() {
            0 => Empty,
            1 => Single(self.0.ilog2() as u8),
            _ => Multiple,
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
    fn test_options_iter() {
        assert!(equal(
            (1..=9).collect::<Bits>().iter_bits(),
            [9, 8, 7, 6, 5, 4, 3, 2, 1]
        ));
    }

    #[test]
    fn test_options_count_discard() {
        let mut opt = (1..=9).collect::<Bits>();
        for n in opt.iter_bits() {
            assert_eq!(opt.characterise(), BitsCharacter::Multiple);
            if n != 3 {
                opt.discard(n);
            }
        }
        assert_eq!(opt.characterise(), BitsCharacter::Single(3));
    }
}
