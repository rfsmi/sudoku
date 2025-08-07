#[derive(PartialEq, Debug)]
pub enum Deduction<T> {
    Inconsistent,
    Certain(T),
    Uncertain,
}

use Deduction::*;

impl<T1> Deduction<T1> {
    pub fn map<T2>(self, f: impl FnOnce(T1) -> T2) -> Deduction<T2> {
        match self {
            Certain(v) => Certain(f(v)),
            Inconsistent => Inconsistent,
            Uncertain => Uncertain,
        }
    }

    pub fn is_certain(&self) -> bool {
        matches!(self, Certain(_))
    }
}
