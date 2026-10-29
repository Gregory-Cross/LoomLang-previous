//! PROPOSED: reduced signed rationals with checked arithmetic; no floating point.

use super::Failure;
use std::cmp::Ordering;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rational {
    numerator: i128,
    denominator: i128,
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl Rational {
    pub const ZERO: Self = Self::integer(0);

    pub const fn integer(numerator: i128) -> Self {
        Self {
            numerator,
            denominator: 1,
        }
    }

    /// PROPOSED: a positive denominator is required; zero reduces to 0/1.
    pub fn new(numerator: i128, denominator: i128) -> Option<Self> {
        if denominator <= 0 {
            return None;
        }
        let g = gcd(numerator.unsigned_abs(), denominator as u128) as i128;
        Some(Self {
            numerator: numerator / g,
            denominator: denominator / g,
        })
    }

    pub const fn numerator(self) -> i128 {
        self.numerator
    }
    pub const fn denominator(self) -> i128 {
        self.denominator
    }

    pub(super) fn add(self, rhs: Self) -> Result<Self, Failure> {
        let g = gcd(self.denominator as u128, rhs.denominator as u128) as i128;
        let a = rhs.denominator / g;
        let b = self.denominator / g;
        let n = self
            .numerator
            .checked_mul(a)
            .and_then(|x| rhs.numerator.checked_mul(b).and_then(|y| x.checked_add(y)))
            .ok_or(Failure::ArithmeticOverflow)?;
        let d = self
            .denominator
            .checked_mul(a)
            .ok_or(Failure::ArithmeticOverflow)?;
        Self::new(n, d).ok_or(Failure::ArithmeticOverflow)
    }

    pub(super) fn neg(self) -> Result<Self, Failure> {
        Ok(Self {
            numerator: self
                .numerator
                .checked_neg()
                .ok_or(Failure::ArithmeticOverflow)?,
            ..self
        })
    }

    pub(super) fn sub(self, rhs: Self) -> Result<Self, Failure> {
        self.add(rhs.neg()?)
    }

    pub(super) fn mul(self, rhs: Self) -> Result<Self, Failure> {
        let g = gcd(self.numerator.unsigned_abs(), rhs.denominator as u128) as i128;
        let h = gcd(rhs.numerator.unsigned_abs(), self.denominator as u128) as i128;
        let n = (self.numerator / g)
            .checked_mul(rhs.numerator / h)
            .ok_or(Failure::ArithmeticOverflow)?;
        let d = (self.denominator / h)
            .checked_mul(rhs.denominator / g)
            .ok_or(Failure::ArithmeticOverflow)?;
        Self::new(n, d).ok_or(Failure::ArithmeticOverflow)
    }

    pub(super) fn div_positive(self, divisor: i128) -> Result<Self, Failure> {
        if divisor <= 0 {
            return Err(Failure::ArithmeticOverflow);
        }
        let g = gcd(self.numerator.unsigned_abs(), divisor as u128) as i128;
        Self::new(
            self.numerator / g,
            self.denominator
                .checked_mul(divisor / g)
                .ok_or(Failure::ArithmeticOverflow)?,
        )
        .ok_or(Failure::ArithmeticOverflow)
    }

    pub(super) fn div(self, rhs: Self) -> Result<Self, Failure> {
        if rhs.numerator == 0 {
            return Err(Failure::ArithmeticOverflow);
        }
        let positive = rhs
            .numerator
            .checked_abs()
            .ok_or(Failure::ArithmeticOverflow)?;
        let inverse = Self::new(rhs.denominator, positive).ok_or(Failure::ArithmeticOverflow)?;
        let result = self.mul(inverse)?;
        if rhs.numerator < 0 {
            result.neg()
        } else {
            Ok(result)
        }
    }

    pub(super) fn abs(self) -> Result<Self, Failure> {
        if self.numerator < 0 {
            self.neg()
        } else {
            Ok(self)
        }
    }
}

// Continued fractions avoid overflowing a cross product during comparisons.
fn positive_cmp(mut a: u128, mut b: u128, mut c: u128, mut d: u128) -> Ordering {
    let mut reverse = false;
    loop {
        let cmp = (a / b).cmp(&(c / d));
        if cmp != Ordering::Equal {
            return if reverse { cmp.reverse() } else { cmp };
        }
        let (ar, cr) = (a % b, c % d);
        if ar == 0 || cr == 0 {
            let cmp = ar.cmp(&cr);
            return if reverse { cmp.reverse() } else { cmp };
        }
        (a, b, c, d) = (b, ar, d, cr);
        reverse = !reverse;
    }
}

impl Ord for Rational {
    fn cmp(&self, rhs: &Self) -> Ordering {
        let sign = self.numerator.signum().cmp(&rhs.numerator.signum());
        if sign != Ordering::Equal {
            return sign;
        }
        let cmp = positive_cmp(
            self.numerator.unsigned_abs(),
            self.denominator as u128,
            rhs.numerator.unsigned_abs(),
            rhs.denominator as u128,
        );
        if self.numerator < 0 {
            cmp.reverse()
        } else {
            cmp
        }
    }
}

impl PartialOrd for Rational {
    fn partial_cmp(&self, rhs: &Self) -> Option<Ordering> {
        Some(self.cmp(rhs))
    }
}
