//! PROPOSED: Cost-only RAW18. Exact primitives precede separately versioned finite observations.
use super::registry::SCHEMA_VERSION;
use std::cmp::Ordering;

pub const PRIMARY_COST_CAP: u64 = 1_000_000;
pub const SCALED_COST_CAP: u64 = 3_000_000;
pub const NUMERIC_VERSION: &str = "i128-ratio-then-finite-f64-and-std-ln-v1";
pub const STUDY_SIZES: [usize; 5] = [6, 8, 12, 16, 20];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Size,
    Shape,
    Diagonal,
    NonPositive,
    Asymmetric,
    CostCap,
    SumOverflow,
    Arithmetic,
    Edge,
    Permutation,
    Allocation,
    NonFinite,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rational {
    num: i128,
    den: i128,
}
impl Rational {
    pub const ZERO: Self = Self { num: 0, den: 1 };
    pub const ONE: Self = Self { num: 1, den: 1 };
    pub fn new(mut num: i128, mut den: i128) -> Result<Self, Error> {
        if den == 0 {
            return Err(Error::Arithmetic);
        }
        if den < 0 {
            num = num.checked_neg().ok_or(Error::Arithmetic)?;
            den = den.checked_neg().ok_or(Error::Arithmetic)?;
        }
        if num == 0 {
            return Ok(Self::ZERO);
        }
        let mut a = num.unsigned_abs();
        let mut b = den as u128;
        while b != 0 {
            let r = a % b;
            a = b;
            b = r;
        }
        let g = i128::try_from(a).map_err(|_| Error::Arithmetic)?;
        Ok(Self {
            num: num / g,
            den: den / g,
        })
    }
    pub fn integer(n: u64) -> Self {
        Self {
            num: i128::from(n),
            den: 1,
        }
    }
    pub fn parts(self) -> (i128, i128) {
        (self.num, self.den)
    }
    pub fn add(self, rhs: Self) -> Result<Self, Error> {
        let a = self.num.checked_mul(rhs.den).ok_or(Error::Arithmetic)?;
        let b = rhs.num.checked_mul(self.den).ok_or(Error::Arithmetic)?;
        Self::new(
            a.checked_add(b).ok_or(Error::Arithmetic)?,
            self.den.checked_mul(rhs.den).ok_or(Error::Arithmetic)?,
        )
    }
    pub fn sub(self, rhs: Self) -> Result<Self, Error> {
        let a = self.num.checked_mul(rhs.den).ok_or(Error::Arithmetic)?;
        let b = rhs.num.checked_mul(self.den).ok_or(Error::Arithmetic)?;
        Self::new(
            a.checked_sub(b).ok_or(Error::Arithmetic)?,
            self.den.checked_mul(rhs.den).ok_or(Error::Arithmetic)?,
        )
    }
    pub fn mul(self, rhs: Self) -> Result<Self, Error> {
        Self::new(
            self.num.checked_mul(rhs.num).ok_or(Error::Arithmetic)?,
            self.den.checked_mul(rhs.den).ok_or(Error::Arithmetic)?,
        )
    }
    pub fn div(self, rhs: Self) -> Result<Self, Error> {
        Self::new(
            self.num.checked_mul(rhs.den).ok_or(Error::Arithmetic)?,
            self.den.checked_mul(rhs.num).ok_or(Error::Arithmetic)?,
        )
    }
    pub fn abs(self) -> Result<Self, Error> {
        Self::new(self.num.checked_abs().ok_or(Error::Arithmetic)?, self.den)
    }
    pub fn compare(self, rhs: Self) -> Result<Ordering, Error> {
        Ok(self
            .num
            .checked_mul(rhs.den)
            .ok_or(Error::Arithmetic)?
            .cmp(&rhs.num.checked_mul(self.den).ok_or(Error::Arithmetic)?))
    }
    pub fn finite(self) -> Result<f64, Error> {
        let value = self.num as f64 / self.den as f64;
        if value.is_finite() {
            Ok(value)
        } else {
            Err(Error::NonFinite)
        }
    }
}

fn space<T>(n: usize) -> Result<Vec<T>, Error> {
    let mut v = Vec::new();
    v.try_reserve_exact(n).map_err(|_| Error::Allocation)?;
    Ok(v)
}

/// Only n and original costs are retained. No family, seed, split, path, label or teacher input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StudyCosts {
    n: usize,
    costs: Vec<u64>,
}
impl StudyCosts {
    pub fn primary(rows: &[Vec<u64>]) -> Result<Self, Error> {
        Self::admit(rows, PRIMARY_COST_CAP)
    }
    fn admit(rows: &[Vec<u64>], cap: u64) -> Result<Self, Error> {
        let n = rows.len();
        if !STUDY_SIZES.contains(&n) {
            return Err(Error::Size);
        }
        if rows.iter().any(|r| r.len() != n) {
            return Err(Error::Shape);
        }
        let mut maximum = 0;
        for u in 0..n {
            if rows[u][u] != 0 {
                return Err(Error::Diagonal);
            }
            for v in u + 1..n {
                let c = rows[u][v];
                if c == 0 || rows[v][u] == 0 {
                    return Err(Error::NonPositive);
                }
                if c != rows[v][u] {
                    return Err(Error::Asymmetric);
                }
                if c > cap {
                    return Err(Error::CostCap);
                }
                maximum = maximum.max(c);
            }
        }
        (n as u64).checked_mul(maximum).ok_or(Error::SumOverflow)?;
        let mut costs = space(n * n)?;
        for r in rows {
            costs.extend_from_slice(r);
        }
        Ok(Self { n, costs })
    }
    pub fn n(&self) -> usize {
        self.n
    }
    pub fn original(&self) -> &[u64] {
        &self.costs
    }
    pub fn cost(&self, u: usize, v: usize) -> Result<u64, Error> {
        if u >= self.n || v >= self.n {
            Err(Error::Edge)
        } else {
            Ok(self.costs[u * self.n + v])
        }
    }
    /// Exact diagnostic transformation of a numerically admitted primary, never a learned input tag.
    pub fn factor_three_of(primary: &Self) -> Result<Self, Error> {
        if primary.costs.iter().any(|&c| c > PRIMARY_COST_CAP) {
            return Err(Error::CostCap);
        }
        let mut rows = space(primary.n)?;
        for u in 0..primary.n {
            let mut row = space(primary.n)?;
            for v in 0..primary.n {
                row.push(
                    primary
                        .cost(u, v)?
                        .checked_mul(3)
                        .ok_or(Error::Arithmetic)?,
                );
            }
            rows.push(row);
        }
        Self::admit(&rows, SCALED_COST_CAP)
    }
    pub fn permuted(&self, new_to_old: &[usize]) -> Result<Self, Error> {
        if new_to_old.len() != self.n {
            return Err(Error::Permutation);
        }
        let mut seen = [false; 20];
        for &x in new_to_old {
            if x >= self.n || seen[x] {
                return Err(Error::Permutation);
            }
            seen[x] = true;
        }
        let mut rows = space(self.n)?;
        for &u in new_to_old {
            let mut row = space(self.n)?;
            for &v in new_to_old {
                row.push(self.cost(u, v)?);
            }
            rows.push(row);
        }
        Self::admit(&rows, SCALED_COST_CAP)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Profile {
    Mean,
    Median,
    Mad,
    Spread,
    SecondGap,
    MinTieFraction,
}
pub const PROFILES: [Profile; 6] = [
    Profile::Mean,
    Profile::Median,
    Profile::Mad,
    Profile::Spread,
    Profile::SecondGap,
    Profile::MinTieFraction,
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HProfile {
    values: [Rational; 6],
}
impl HProfile {
    pub fn value(&self, p: Profile) -> Rational {
        self.values[p as usize]
    }
    pub fn exact(&self) -> &[Rational; 6] {
        &self.values
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExactValue {
    Ratio(Rational),
    NaturalLogNodeCount(usize),
}
impl ExactValue {
    pub fn finite(self) -> Result<f64, Error> {
        let value = match self {
            Self::Ratio(r) => r.finite()?,
            Self::NaturalLogNodeCount(n) => (n as f64).ln(),
        };
        if value.is_finite() {
            Ok(value)
        } else {
            Err(Error::NonFinite)
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Raw18 {
    values: [ExactValue; 18],
}
impl Raw18 {
    pub fn exact(&self) -> &[ExactValue; 18] {
        &self.values
    }
    pub fn schema(&self) -> &'static str {
        SCHEMA_VERSION
    }
    pub fn numeric_version(&self) -> &'static str {
        NUMERIC_VERSION
    }
    pub fn observations(&self) -> Result<[f64; 18], Error> {
        let mut out = [0.0; 18];
        for (i, v) in self.values.iter().enumerate() {
            out[i] = v.finite()?;
        }
        Ok(out)
    }
}

fn median_costs(sorted: &[u64]) -> Result<Rational, Error> {
    let n = sorted.len();
    if n == 0 {
        return Err(Error::Arithmetic);
    }
    if n % 2 == 1 {
        Ok(Rational::integer(sorted[n / 2]))
    } else {
        Rational::integer(sorted[n / 2 - 1])
            .add(Rational::integer(sorted[n / 2]))?
            .div(Rational::integer(2))
    }
}
fn median_ratios(values: &mut [Rational]) -> Result<Rational, Error> {
    for at in 1..values.len() {
        let mut j = at;
        while j > 0 && values[j - 1].compare(values[j])? == Ordering::Greater {
            values.swap(j - 1, j);
            j -= 1;
        }
    }
    let n = values.len();
    if n == 0 {
        return Err(Error::Arithmetic);
    }
    if n % 2 == 1 {
        Ok(values[n / 2])
    } else {
        values[n / 2 - 1]
            .add(values[n / 2])?
            .div(Rational::integer(2))
    }
}

/// Exact original-C provenance, all six H fields and all average-tie ranks for later leaf modules.
#[derive(Clone, Debug)]
pub struct RawContext {
    costs: StudyCosts,
    scale: Rational,
    profiles: Vec<HProfile>,
    ranks: Vec<Rational>,
}
impl RawContext {
    pub fn build(costs: StudyCosts) -> Result<Self, Error> {
        let n = costs.n;
        let mut unordered = space(n * (n - 1) / 2)?;
        for u in 0..n {
            for v in u + 1..n {
                unordered.push(costs.cost(u, v)?);
            }
        }
        unordered.sort_unstable();
        let scale = median_costs(&unordered)?;
        let mut profiles = space(n)?;
        let mut ranks = space(n * n)?;
        ranks.resize(n * n, Rational::ZERO);
        for u in 0..n {
            let mut row = space(n - 1)?;
            for v in 0..n {
                if u != v {
                    row.push(costs.cost(u, v)?);
                }
            }
            row.sort_unstable();
            let median = median_costs(&row)?;
            let mut sum = 0_u64;
            for &c in &row {
                sum = sum.checked_add(c).ok_or(Error::Arithmetic)?;
            }
            let mean = Rational::new(i128::from(sum), (n - 1) as i128)?;
            let mut deviations = space(n - 1)?;
            for &c in &row {
                deviations.push(Rational::integer(c).sub(median)?.abs()?);
            }
            let mad = median_ratios(&mut deviations)?;
            let minimum = row[0];
            let ties = row.iter().filter(|&&x| x == minimum).count();
            profiles.push(HProfile {
                values: [
                    mean.div(scale)?,
                    median.div(scale)?,
                    mad.div(scale)?,
                    Rational::integer(row[n - 2] - minimum).div(scale)?,
                    Rational::integer(row[1] - minimum).div(scale)?,
                    Rational::new(ties as i128, (n - 1) as i128)?,
                ],
            });
            for v in 0..n {
                if u == v {
                    continue;
                }
                let c = costs.cost(u, v)?;
                let cheaper = row.iter().filter(|&&x| x < c).count();
                let tied = row.iter().filter(|&&x| x == c).count();
                ranks[u * n + v] =
                    Rational::new((2 * cheaper + tied - 1) as i128, (2 * (n - 2)) as i128)?;
            }
        }
        Ok(Self {
            costs,
            scale,
            profiles,
            ranks,
        })
    }
    pub fn costs(&self) -> &StudyCosts {
        &self.costs
    }
    pub fn scale(&self) -> Rational {
        self.scale
    }
    pub fn h(&self, u: usize) -> Result<&HProfile, Error> {
        self.profiles.get(u).ok_or(Error::Edge)
    }
    pub fn rank(&self, u: usize, v: usize) -> Result<Rational, Error> {
        if u >= self.costs.n || v >= self.costs.n || u == v {
            Err(Error::Edge)
        } else {
            Ok(self.ranks[u * self.costs.n + v])
        }
    }
    pub fn edge(&self, u: usize, v: usize) -> Result<Raw18, Error> {
        let ru = self.rank(u, v)?;
        let rv = self.rank(v, u)?;
        let c = self.costs.cost(u, v)?;
        let n = self.costs.n;
        let mut min_u = u64::MAX;
        let mut min_v = u64::MAX;
        for w in 0..n {
            if w != u {
                min_u = min_u.min(self.costs.cost(u, w)?);
            }
            if w != v {
                min_v = min_v.min(self.costs.cost(v, w)?);
            }
        }
        let two = Rational::integer(2);
        let mut values = [ExactValue::Ratio(Rational::ZERO); 18];
        values[0] = ExactValue::Ratio(Rational::integer(c).div(self.scale)?);
        values[1] = ExactValue::Ratio(ru.add(rv)?.div(two)?);
        values[2] = ExactValue::Ratio(ru.sub(rv)?.abs()?);
        values[3] = ExactValue::Ratio(if ru.compare(rv)? == Ordering::Greater {
            rv
        } else {
            ru
        });
        values[4] = ExactValue::Ratio(
            Rational::integer(c - min_u)
                .add(Rational::integer(c - min_v))?
                .div(two)?
                .div(self.scale)?,
        );
        values[5] = ExactValue::NaturalLogNodeCount(n);
        for p in PROFILES {
            let a = self.h(u)?.value(p);
            let b = self.h(v)?.value(p);
            let at = 6 + 2 * (p as usize);
            values[at] = ExactValue::Ratio(a.add(b)?.div(two)?);
            values[at + 1] = ExactValue::Ratio(a.sub(b)?.abs()?);
        }
        Ok(Raw18 { values })
    }
}
