//! Own typed mathematical representation. This is not a canonical wire schema.
use crate::meter::Meter;

pub type Check<T> = Result<T, Failure>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rejected {
    Malformed,
    SubjectMismatch,
    TourInvalid,
    ClaimValueMismatch,
    LiftPremise,
    AtomThresholdFalse,
    NonminimalTree,
    NonminimalRootPair,
    ScopeMismatch,
    StaleResponse,
    InconsistentUpperLower,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Inconclusive {
    ArithmeticOverflow,
    WorkExhausted,
    WorkspaceExhausted,
    Interrupted,
    UnsupportedProfile,
    HeldEncoding,
    HeldTrustChannel,
    HeldToolProfile,
    HeldResourceAccount,
    HeldReceiver,
    HeldCache,
    HeldDiscovery,
    HeldExposureLedger,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Disposition {
    Rejected(Rejected),
    Inconclusive(Inconclusive),
}

/// Fixed-size witnesses: no uncharged error string or unbounded evidence dump.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Witness {
    None,
    Exchange {
        entering: (usize, usize),
        removed: (usize, usize),
        edge_weight: i128,
        path_maximum: i128,
    },
    RootPair {
        submitted: [usize; 2],
        better: [usize; 2],
    },
    AtomCycle {
        order: [usize; 9],
        length: usize,
        cost: i128,
        threshold: i128,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    pub disposition: Disposition,
    pub witness: Witness,
}

impl Failure {
    pub fn reject(reason: Rejected) -> Self {
        Self {
            disposition: Disposition::Rejected(reason),
            witness: Witness::None,
        }
    }
    pub fn inconclusive(reason: Inconclusive) -> Self {
        Self {
            disposition: Disposition::Inconclusive(reason),
            witness: Witness::None,
        }
    }
    pub fn arithmetic() -> Self {
        Self::inconclusive(Inconclusive::ArithmeticOverflow)
    }
    pub fn witnessed(reason: Rejected, witness: Witness) -> Self {
        Self {
            disposition: Disposition::Rejected(reason),
            witness,
        }
    }
}

/// Exact unreduced N/s is retained, including the bound's actual scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rational {
    pub numerator: i128,
    pub denominator: i128,
}
impl Rational {
    pub fn new(numerator: i128, denominator: i128) -> Check<Self> {
        if denominator <= 0 {
            return Err(Failure::reject(Rejected::Malformed));
        }
        Ok(Self {
            numerator,
            denominator,
        })
    }
    fn reduced(self) -> Check<(i128, i128)> {
        if self.denominator <= 0 {
            return Err(Failure::reject(Rejected::Malformed));
        }
        let mut a = self.numerator.unsigned_abs();
        let mut b = self.denominator as u128;
        while b != 0 {
            let r = a % b;
            a = b;
            b = r;
        }
        // gcd <= positive denominator <= i128::MAX, even for i128::MIN.
        let gcd = i128::try_from(a).map_err(|_| Failure::arithmetic())?;
        Ok((self.numerator / gcd, self.denominator / gcd))
    }
    pub fn equivalent(self, other: Self) -> Check<bool> {
        Ok(self.reduced()? == other.reduced()?)
    }
    pub fn greater_than(self, other: Self) -> Check<bool> {
        let (a, b) = self.reduced()?;
        let (c, d) = other.reduced()?;
        let left = a.checked_mul(d).ok_or_else(Failure::arithmetic)?;
        let right = c.checked_mul(b).ok_or_else(Failure::arithmetic)?;
        Ok(left > right)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Matrix {
    cities: Vec<u64>,
    upper: Vec<i128>,
}
impl Matrix {
    /// All original edges, in row-major unordered-pair order; never a sparse graph.
    /// Inputs are already owned by the caller. Their transport/allocation is not
    /// claimed as paid by this local semantic-operation counter.
    pub fn new(cities: Vec<u64>, upper: Vec<i128>, meter: &mut Meter) -> Check<Self> {
        meter.step("domain-count")?;
        let n = cities.len();
        if n < 3 {
            return Err(Failure::reject(Rejected::SubjectMismatch));
        }
        let count = n.checked_mul(n - 1).ok_or_else(Failure::arithmetic)? / 2;
        if upper.len() != count {
            return Err(Failure::reject(Rejected::SubjectMismatch));
        }
        for (i, city) in cities.iter().enumerate() {
            for other in &cities[..i] {
                meter.step("city-identity")?;
                if city == other {
                    return Err(Failure::reject(Rejected::SubjectMismatch));
                }
            }
        }
        for cost in &upper {
            meter.step("original-cost")?;
            if *cost < 0 {
                return Err(Failure::reject(Rejected::SubjectMismatch));
            }
        }
        Ok(Self { cities, upper })
    }
    pub fn len(&self) -> usize {
        self.cities.len()
    }
    pub fn is_empty(&self) -> bool {
        self.cities.is_empty()
    }
    pub fn cities(&self) -> &[u64] {
        &self.cities
    }
    pub fn upper(&self) -> &[i128] {
        &self.upper
    }
    pub fn edge(&self, u: usize, v: usize) -> Check<i128> {
        if u >= self.len() || v >= self.len() || u == v {
            return Err(Failure::reject(Rejected::Malformed));
        }
        let (a, b) = if u < v { (u, v) } else { (v, u) };
        let twice_n = self.len().checked_mul(2).ok_or_else(Failure::arithmetic)?;
        let row = twice_n
            .checked_sub(a)
            .and_then(|x| x.checked_sub(1))
            .ok_or_else(Failure::arithmetic)?;
        let offset = a.checked_mul(row).ok_or_else(Failure::arithmetic)? / 2;
        let index = offset
            .checked_add(b - a - 1)
            .ok_or_else(Failure::arithmetic)?;
        self.upper
            .get(index)
            .copied()
            .ok_or_else(|| Failure::reject(Rejected::Malformed))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    GlobalOriginal,
    Conditional,
    ExactCompletion,
    Order,
    Replace,
    Exclusion,
    Routing,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProofFamily {
    Enumeration,
    Unimplemented,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TourCertificate {
    pub closed_order: Vec<usize>,
    pub claimed: Rational,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cut {
    pub members: Vec<usize>,
    pub coefficient: i128,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AtomCertificate {
    pub cuts: Vec<Cut>,
    pub atom_members: Vec<Vec<usize>>,
    pub city_to_atom: Vec<usize>,
    pub auxiliary_upper: Vec<i128>,
    pub threshold: i128,
    pub family: ProofFamily,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Contribution {
    pub inequality: AtomCertificate,
    pub multiplier: i128,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OneTreeCertificate {
    pub root: usize,
    pub scale: i128,
    pub potentials: Vec<i128>,
    pub contributions: Vec<Contribution>,
    pub nonroot_edges: Vec<(usize, usize)>,
    pub root_neighbors: [usize; 2],
    pub claimed: Rational,
    /// If present, recheck the whole original-domain tour, not an untrusted U number.
    pub upper_tour: Option<TourCertificate>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Claim {
    Tour(TourCertificate),
    Atom(AtomCertificate),
    OneTree(OneTreeCertificate),
}

/// A mathematical result has no request/trust/publication authority.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MathematicalValue {
    TourUpper(Rational),
    AtomInequality(i128),
    RootOneTreeLower(Rational),
}
