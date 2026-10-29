//! PROPOSED: All-neighbor REACHED24, exact population moments, then finite observations.
//! SOURCE: Column descriptors and H profiles are borrowed from G08-01, never redefined.
use super::raw::{Error, PROFILES, Profile, Raw18, RawContext, StudyCosts};
use super::registry::{COLUMNS, Column, Group, SCHEMA_VERSION};
use std::cmp::Ordering;

pub const NUMERIC_VERSION: &str = "u2560-top-two-limbs-ratio-f64-sqrt-endpoints-v1";
const WORDS: usize = 40;

// PROPOSED: Domain-derived bound, not an arbitrary arithmetic refusal threshold.
// n<=20, C<=3e6, s=a/b with a<=6e6,b<=2. Each d=a+b*C<2^24.
// P=product(d)<2^456; W=sum(P/d)<2^461; L=2*(n-1)*a<2^28.
// All H<=3e6<2^22, so integer h=L*H<2^50, S<2^511,T<2^561.
// Variance (T*W-S*S)/(W*L)^2 has <1022/<978 bits. Endpoint mean
// and every semantic-equivalence cross product fit <2001 bits. 2560 bits
// accommodate all these operations, including checked carry intermediates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Nat([u64; WORDS]);

impl Nat {
    const ZERO: Self = Self([0; WORDS]);
    fn small(n: u64) -> Self {
        let mut out = Self::ZERO;
        out.0[0] = n;
        out
    }
    fn len(&self) -> usize {
        self.0.iter().rposition(|&w| w != 0).map_or(0, |i| i + 1)
    }
    fn cmp(&self, rhs: &Self) -> Ordering {
        self.0.iter().rev().cmp(rhs.0.iter().rev())
    }
    fn add(self, rhs: Self) -> Result<Self, Error> {
        let mut out = Self::ZERO;
        let mut carry = 0_u128;
        for i in 0..WORDS {
            let sum = u128::from(self.0[i]) + u128::from(rhs.0[i]) + carry;
            out.0[i] = sum as u64;
            carry = sum >> 64;
        }
        if carry != 0 {
            Err(Error::Arithmetic)
        } else {
            Ok(out)
        }
    }
    fn sub(self, rhs: Self) -> Result<Self, Error> {
        if self.cmp(&rhs) == Ordering::Less {
            return Err(Error::Arithmetic);
        }
        let mut out = Self::ZERO;
        let mut borrow = false;
        for i in 0..WORDS {
            let (a, b1) = self.0[i].overflowing_sub(rhs.0[i]);
            let (b, b2) = a.overflowing_sub(u64::from(borrow));
            out.0[i] = b;
            borrow = b1 || b2;
        }
        if borrow {
            Err(Error::Arithmetic)
        } else {
            Ok(out)
        }
    }
    fn mul(self, rhs: Self) -> Result<Self, Error> {
        let mut out = Self::ZERO;
        for i in 0..self.len() {
            let mut carry = 0_u128;
            for j in 0..rhs.len() {
                let at = i + j;
                if at >= WORDS {
                    if self.0[i] != 0 && rhs.0[j] != 0 {
                        return Err(Error::Arithmetic);
                    }
                    continue;
                }
                let sum =
                    u128::from(self.0[i]) * u128::from(rhs.0[j]) + u128::from(out.0[at]) + carry;
                out.0[at] = sum as u64;
                carry = sum >> 64;
            }
            let mut at = i + rhs.len();
            while carry != 0 {
                if at >= WORDS {
                    return Err(Error::Arithmetic);
                }
                let sum = u128::from(out.0[at]) + carry;
                out.0[at] = sum as u64;
                carry = sum >> 64;
                at += 1;
            }
        }
        Ok(out)
    }
    fn div_small(self, divisor: u64) -> Result<Self, Error> {
        if divisor == 0 {
            return Err(Error::Arithmetic);
        }
        let mut out = Self::ZERO;
        let mut rem = 0_u128;
        for i in (0..WORDS).rev() {
            let value = (rem << 64) | u128::from(self.0[i]);
            out.0[i] = (value / u128::from(divisor)) as u64;
            rem = value % u128::from(divisor);
        }
        if rem != 0 {
            Err(Error::Arithmetic)
        } else {
            Ok(out)
        }
    }
    // PROPOSED: Leading two base-2^64 limbs are converted to binary64;
    // the separately retained exponent prevents overflowing large exact operands.
    fn leading(self) -> (f64, i32) {
        let len = self.len();
        if len == 0 {
            return (0.0, 0);
        }
        let high = self.0[len - 1] as f64;
        let next = if len > 1 {
            self.0[len - 2] as f64 / 18_446_744_073_709_551_616.0
        } else {
            0.0
        };
        (high + next, (64 * (len - 1)) as i32)
    }
}

/// PROPOSED: Unreduced exact nonnegative rational; words are little endian.
/// Structural operand equality is not rational equality. Use `equivalent`.
#[derive(Clone, Copy, Debug)]
pub struct ExactRatio {
    numerator: Nat,
    denominator: Nat,
}

impl ExactRatio {
    fn new(numerator: Nat, denominator: Nat) -> Result<Self, Error> {
        if denominator == Nat::ZERO {
            return Err(Error::Arithmetic);
        }
        Ok(Self {
            numerator,
            denominator,
        })
    }
    pub fn numerator_words(&self) -> &[u64] {
        &self.numerator.0
    }
    pub fn denominator_words(&self) -> &[u64] {
        &self.denominator.0
    }
    pub fn equivalent(&self, rhs: &Self) -> Result<bool, Error> {
        Ok(self.numerator.mul(rhs.denominator)? == rhs.numerator.mul(self.denominator)?)
    }
    pub fn finite(&self) -> Result<f64, Error> {
        let (a, ae) = self.numerator.leading();
        let (b, be) = self.denominator.leading();
        let value = (a / b) * 2.0_f64.powi(ae - be);
        if value.is_finite() && value >= 0.0 {
            Ok(value)
        } else {
            Err(Error::NonFinite)
        }
    }
    fn endpoint_mean(self, rhs: Self) -> Result<Self, Error> {
        Self::new(
            self.numerator
                .mul(rhs.denominator)?
                .add(rhs.numerator.mul(self.denominator)?)?,
            self.denominator.mul(rhs.denominator)?.mul(Nat::small(2))?,
        )
    }
    fn endpoint_absdiff(self, rhs: Self) -> Result<Self, Error> {
        let a = self.numerator.mul(rhs.denominator)?;
        let b = rhs.numerator.mul(self.denominator)?;
        let numerator = if a.cmp(&b) == Ordering::Less {
            b.sub(a)?
        } else {
            a.sub(b)?
        };
        Self::new(numerator, self.denominator.mul(rhs.denominator)?)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Moment {
    pub mean: ExactRatio,
    pub population_variance: ExactRatio,
}

#[derive(Clone, Copy, Debug)]
pub struct NeighborWeight {
    pub neighbor: usize,
    pub normalized: ExactRatio,
}

#[derive(Debug)]
struct Node {
    weights: Vec<NeighborWeight>,
    moments: [Moment; 6],
}

/// PROPOSED: Exact H moments at every node. No sampling, fitted plane, label or metadata input.
#[derive(Debug)]
pub struct ReachedContext {
    nodes: Vec<Node>,
}

fn space<T>(n: usize) -> Result<Vec<T>, Error> {
    let mut out = Vec::new();
    out.try_reserve_exact(n).map_err(|_| Error::Allocation)?;
    Ok(out)
}

impl ReachedContext {
    pub fn build(raw: &RawContext) -> Result<Self, Error> {
        let n = raw.costs().n();
        let (a, b) = raw.scale().parts();
        let a = u64::try_from(a).map_err(|_| Error::Arithmetic)?;
        let b = u64::try_from(b).map_err(|_| Error::Arithmetic)?;
        let common_h = 2_u64
            .checked_mul((n - 1) as u64)
            .and_then(|x| x.checked_mul(a))
            .ok_or(Error::Arithmetic)?;
        if common_h == 0 {
            return Err(Error::Arithmetic);
        }
        let zero = ExactRatio::new(Nat::ZERO, Nat::small(1))?;
        let blank = Moment {
            mean: zero,
            population_variance: zero,
        };
        let mut nodes = space(n)?;
        for u in 0..n {
            let mut denominators = [0_u64; 20];
            let mut product = Nat::small(1);
            for (w, d) in denominators.iter_mut().enumerate().take(n) {
                if w == u {
                    continue;
                }
                *d = a
                    .checked_add(
                        b.checked_mul(raw.costs().cost(u, w)?)
                            .ok_or(Error::Arithmetic)?,
                    )
                    .ok_or(Error::Arithmetic)?;
                product = product.mul(Nat::small(*d))?;
            }
            // SOURCE: a/(a+b*C) has the common factor a, which cancels in normalization.
            let mut integer_weights = [Nat::ZERO; 20];
            let mut total = Nat::ZERO;
            for w in 0..n {
                if w != u {
                    integer_weights[w] = product.div_small(denominators[w])?;
                    total = total.add(integer_weights[w])?;
                }
            }
            let mut weights = space(n - 1)?;
            for (w, &weight) in integer_weights.iter().enumerate().take(n) {
                if w != u {
                    weights.push(NeighborWeight {
                        neighbor: w,
                        normalized: ExactRatio::new(weight, total)?,
                    });
                }
            }
            let mut moments = [blank; 6];
            for p in PROFILES {
                let mut sum = Nat::ZERO;
                let mut squares = Nat::ZERO;
                for (w, &weight) in integer_weights.iter().enumerate().take(n) {
                    if w == u {
                        continue;
                    }
                    let (hn, hd) = raw.h(w)?.value(p).parts();
                    let hn = u64::try_from(hn).map_err(|_| Error::Arithmetic)?;
                    let hd = u64::try_from(hd).map_err(|_| Error::Arithmetic)?;
                    if hd == 0 || common_h % hd != 0 {
                        return Err(Error::Arithmetic);
                    }
                    let h = Nat::small(hn.checked_mul(common_h / hd).ok_or(Error::Arithmetic)?);
                    sum = sum.add(weight.mul(h)?)?;
                    squares = squares.add(weight.mul(h)?.mul(h)?)?;
                }
                let denominator = total.mul(Nat::small(common_h))?;
                moments[p as usize] = Moment {
                    mean: ExactRatio::new(sum, denominator)?,
                    population_variance: ExactRatio::new(
                        squares.mul(total)?.sub(sum.mul(sum)?)?,
                        denominator.mul(denominator)?,
                    )?,
                };
            }
            nodes.push(Node { weights, moments });
        }
        Ok(Self { nodes })
    }
    pub fn n(&self) -> usize {
        self.nodes.len()
    }
    pub fn weights(&self, u: usize) -> Result<&[NeighborWeight], Error> {
        Ok(&self.nodes.get(u).ok_or(Error::Edge)?.weights)
    }
    pub fn moment(&self, u: usize, p: Profile) -> Result<&Moment, Error> {
        Ok(&self.nodes.get(u).ok_or(Error::Edge)?.moments[p as usize])
    }
    pub fn edge(&self, u: usize, v: usize) -> Result<Reached24, Error> {
        if u == v || u >= self.n() || v >= self.n() {
            return Err(Error::Edge);
        }
        let zero = ExactRatio::new(Nat::ZERO, Nat::small(1))?;
        let mut values = [ExactObservation::Ratio(zero); 24];
        for p in PROFILES {
            let a = self.moment(u, p)?;
            let b = self.moment(v, p)?;
            let at = 4 * p as usize;
            values[at] = ExactObservation::Ratio(a.mean.endpoint_mean(b.mean)?);
            values[at + 1] = ExactObservation::Ratio(a.mean.endpoint_absdiff(b.mean)?);
            values[at + 2] =
                ExactObservation::SqrtMean(a.population_variance, b.population_variance);
            values[at + 3] =
                ExactObservation::SqrtAbsDiff(a.population_variance, b.population_variance);
        }
        Ok(Reached24 { values })
    }
}

/// PROPOSED: Square roots remain symbolic until finite conversion is requested.
#[derive(Clone, Copy, Debug)]
pub enum ExactObservation {
    Ratio(ExactRatio),
    SqrtMean(ExactRatio, ExactRatio),
    SqrtAbsDiff(ExactRatio, ExactRatio),
}
impl ExactObservation {
    pub fn finite(&self) -> Result<f64, Error> {
        let value = match self {
            Self::Ratio(r) => r.finite()?,
            Self::SqrtMean(a, b) => (a.finite()?.sqrt() + b.finite()?.sqrt()) / 2.0,
            Self::SqrtAbsDiff(a, b) => (a.finite()?.sqrt() - b.finite()?.sqrt()).abs(),
        };
        if value.is_finite() {
            Ok(value)
        } else {
            Err(Error::NonFinite)
        }
    }
}

#[derive(Debug)]
pub struct Reached24 {
    values: [ExactObservation; 24],
}
impl Reached24 {
    pub fn exact(&self) -> &[ExactObservation; 24] {
        &self.values
    }
    pub fn schema(&self) -> &'static str {
        SCHEMA_VERSION
    }
    pub fn numeric_version(&self) -> &'static str {
        NUMERIC_VERSION
    }
    pub fn columns(&self) -> impl Iterator<Item = &'static Column> {
        COLUMNS.iter().filter(|c| c.group == Group::Reached)
    }
    pub fn observations(&self) -> Result<[f64; 24], Error> {
        let mut out = [0.0; 24];
        for (i, v) in self.values.iter().enumerate() {
            out[i] = v.finite()?;
        }
        Ok(out)
    }
}

/// PROPOSED: Required RAW/REACHED construction and observation are all-or-error.
/// There is no optional-group missingness or partial numeric-record recovery here.
#[derive(Debug)]
pub struct RequiredContext {
    raw: RawContext,
    reached: ReachedContext,
}
#[derive(Debug)]
pub struct RequiredRecord {
    pub raw: Raw18,
    pub reached: Reached24,
}
impl RequiredContext {
    pub fn primary(rows: &[Vec<u64>]) -> Result<Self, Error> {
        Self::from_raw(RawContext::build(StudyCosts::primary(rows)?)?)
    }
    pub fn from_raw(raw: RawContext) -> Result<Self, Error> {
        let reached = ReachedContext::build(&raw)?;
        Ok(Self { raw, reached })
    }
    pub fn edge(&self, u: usize, v: usize) -> Result<RequiredRecord, Error> {
        Ok(RequiredRecord {
            raw: self.raw.edge(u, v)?,
            reached: self.reached.edge(u, v)?,
        })
    }
}
impl RequiredRecord {
    pub fn observations(&self) -> Result<([f64; 18], [f64; 24]), Error> {
        Ok((self.raw.observations()?, self.reached.observations()?))
    }
}

#[cfg(test)]
#[path = "tests/reached.rs"]
mod tests;
