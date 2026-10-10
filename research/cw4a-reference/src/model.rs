use crate::{Failure, Meter, Stage};

/// Explicit test/proposed reference parameters, not adopted joint wire widths
/// or owner capacity gates. No default profile can silently launch a campaign.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NumericProfile {
    pub max_cities: usize,
    pub max_original_cost: i64,
    pub max_cuts_per_inequality: usize,
    pub max_inequalities: usize,
    pub max_abs_potential: i128,
}

pub struct Instance<'a> {
    n: usize,
    costs: &'a [i64],
    profile: NumericProfile,
}

impl<'a> Instance<'a> {
    pub fn new(
        n: usize,
        costs: &'a [i64],
        profile: NumericProfile,
        meter: &mut Meter,
    ) -> Result<Self, Failure> {
        meter.charge(Stage::Admission, 1)?;
        if n < 3 {
            return Err(Failure::Malformed("original city domain"));
        }
        if profile.max_cities < 3 || profile.max_original_cost < 0 || profile.max_abs_potential < 0
        {
            return Err(Failure::Malformed("numeric profile"));
        }
        if n > profile.max_cities {
            return Err(Failure::CapacityEnvelope("city population"));
        }
        if costs.len() != edge_count(n)? {
            return Err(Failure::Malformed("complete packed extent"));
        }
        for &cost in costs {
            meter.charge(Stage::Admission, 1)?;
            if cost < 0 {
                return Err(Failure::Malformed("original cost envelope"));
            }
            if cost > profile.max_original_cost {
                return Err(Failure::CapacityEnvelope("original cost magnitude"));
            }
        }
        Ok(Self { n, costs, profile })
    }

    pub fn cities(&self) -> usize {
        self.n
    }
    pub fn profile(&self) -> NumericProfile {
        self.profile
    }
    pub fn original_costs(&self) -> &[i64] {
        self.costs
    }
    pub(crate) fn cost(
        &self,
        u: usize,
        v: usize,
        stage: Stage,
        meter: &mut Meter,
    ) -> Result<i128, Failure> {
        meter.charge(stage, 1)?;
        Ok(i128::from(self.costs[index(self.n, u, v)?]))
    }
}

pub(crate) fn edge_count(n: usize) -> Result<usize, Failure> {
    n.checked_mul(n.checked_sub(1).ok_or(Failure::Malformed("city count"))?)
        .and_then(|v| v.checked_div(2))
        .ok_or(Failure::ArithmeticOverflow(Stage::Admission))
}

pub(crate) fn index(n: usize, u: usize, v: usize) -> Result<usize, Failure> {
    if u >= n || v >= n || u == v {
        return Err(Failure::Malformed("edge endpoints"));
    }
    let (a, b) = if u < v { (u, v) } else { (v, u) };
    let twice = n
        .checked_mul(2)
        .ok_or(Failure::ArithmeticOverflow(Stage::Admission))?;
    let factor = twice
        .checked_sub(a)
        .and_then(|x| x.checked_sub(1))
        .ok_or(Failure::ArithmeticOverflow(Stage::Admission))?;
    a.checked_mul(factor)
        .and_then(|x| x.checked_div(2))
        .and_then(|x| x.checked_add(b - a - 1))
        .ok_or(Failure::ArithmeticOverflow(Stage::Admission))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rational {
    pub numerator: i128,
    pub denominator: i128,
}

impl Rational {
    pub fn compare(self, other: Self, meter: &mut Meter) -> Result<std::cmp::Ordering, Failure> {
        meter.charge(Stage::Proposal, 1)?;
        if self.denominator <= 0 || other.denominator <= 0 {
            return Err(Failure::Malformed("rational scale"));
        }
        let a = self
            .numerator
            .checked_mul(other.denominator)
            .ok_or(Failure::ArithmeticOverflow(Stage::Proposal))?;
        let b = other
            .numerator
            .checked_mul(self.denominator)
            .ok_or(Failure::ArithmeticOverflow(Stage::Proposal))?;
        Ok(a.cmp(&b))
    }
}

#[derive(Clone, Copy)]
pub struct Cut<'a> {
    pub members: &'a [usize],
    pub alpha: i64,
}

#[derive(Clone, Copy)]
pub struct SuppliedInequality<'a> {
    pub cuts: &'a [Cut<'a>],
    pub beta: i128,
}

/// Structural, cut-derived producer operands under a supplied hypothesis.
/// Neither the threshold nor the original lift has independent verification.
pub struct PreparedInequality {
    pub(crate) coefficients: Vec<i128>,
    pub(crate) beta: i128,
    pub(crate) atoms: usize,
}

impl PreparedInequality {
    pub fn proposed_coefficients(&self) -> &[i128] {
        &self.coefficients
    }
    pub fn proposed_beta(&self) -> i128 {
        self.beta
    }
    pub fn atoms(&self) -> usize {
        self.atoms
    }
}

pub fn prepare_inequality(
    instance: &Instance<'_>,
    supplied: SuppliedInequality<'_>,
    meter: &mut Meter,
) -> Result<PreparedInequality, Failure> {
    let n = instance.n;
    meter.charge(Stage::Acquisition, 1)?;
    if supplied.cuts.len() > instance.profile.max_cuts_per_inequality {
        return Err(Failure::CapacityEnvelope("cut population"));
    }
    let cells = n
        .checked_mul(supplied.cuts.len())
        .ok_or(Failure::ArithmeticOverflow(Stage::Mapping))?;
    let mut membership = meter.filled(Stage::Mapping, cells, false)?;
    for (j, cut) in supplied.cuts.iter().enumerate() {
        meter.charge(Stage::Mapping, 1)?;
        if cut.alpha < 0 || cut.members.is_empty() || cut.members.len() >= n {
            return Err(Failure::Malformed("proper nonnegative cut"));
        }
        let mut previous = None;
        for &v in cut.members {
            meter.charge(Stage::Mapping, 1)?;
            if v >= n || previous.is_some_and(|p| p >= v) {
                return Err(Failure::Malformed("cut city/order/duplicate"));
            }
            membership[j * n + v] = true;
            previous = Some(v);
        }
    }
    let mut labels = meter.filled(Stage::Mapping, n, 0usize)?;
    let mut atoms = 0usize;
    for v in 0..n {
        meter.charge(Stage::Mapping, 1)?;
        let mut found = None;
        for u in 0..v {
            meter.charge(Stage::Mapping, 1)?;
            let mut equal = true;
            for j in 0..supplied.cuts.len() {
                meter.charge(Stage::Mapping, 1)?;
                if membership[j * n + u] != membership[j * n + v] {
                    equal = false;
                    break;
                }
            }
            if equal {
                found = Some(labels[u]);
                break;
            }
        }
        match found {
            Some(label) => labels[v] = label,
            None => {
                labels[v] = atoms;
                atoms = atoms
                    .checked_add(1)
                    .ok_or(Failure::ArithmeticOverflow(Stage::Mapping))?;
            }
        }
    }
    // The all-zero signature participates in this full-city construction.
    if !(3..=8).contains(&atoms) {
        return Err(Failure::UnsupportedProofProfile);
    }
    let mut coefficients = meter.filled(Stage::Mapping, edge_count(n)?, 0i128)?;
    for u in 0..n {
        for v in u + 1..n {
            meter.charge(Stage::Mapping, 1)?;
            let mut sum = 0i128;
            for (j, cut) in supplied.cuts.iter().enumerate() {
                meter.charge(Stage::Mapping, 1)?;
                if membership[j * n + u] != membership[j * n + v] {
                    sum = sum
                        .checked_add(i128::from(cut.alpha))
                        .ok_or(Failure::ArithmeticOverflow(Stage::Mapping))?;
                }
            }
            coefficients[index(n, u, v)?] = sum;
        }
    }
    Ok(PreparedInequality {
        coefficients,
        beta: supplied.beta,
        atoms,
    })
}
