use cw4a_reference::{Failure, Meter, Stage};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaseId {
    Line8,
    Cycles8,
    Zero3,
}
impl CaseId {
    pub fn name(self) -> &'static str {
        match self {
            Self::Line8 => "DEV-F3-LINE8",
            Self::Cycles8 => "DEV-F7-CYCLES8",
            Self::Zero3 => "DEV-E0-N3-R000",
        }
    }
    pub fn n(self) -> usize {
        if self == Self::Zero3 { 3 } else { 8 }
    }
}

pub struct Case {
    id: CaseId,
    packed: Vec<i64>,
    seed: Vec<usize>,
}
impl Case {
    pub fn id(&self) -> CaseId {
        self.id
    }
    pub fn costs(&self) -> &[i64] {
        &self.packed
    }
    pub fn seed(&self) -> &[usize] {
        &self.seed
    }
    pub fn n(&self) -> usize {
        self.id.n()
    }
}

// Primary packed-pair construction. No optimizer or expectation is supplied.
pub fn build(id: CaseId, meter: &mut Meter) -> Result<Case, Failure> {
    let n = id.n();
    let mut packed = meter.reserve(Stage::Admission, n * (n - 1) / 2)?;
    for u in 0..n {
        for v in u + 1..n {
            meter.charge(Stage::Admission, 1)?;
            let cost = match id {
                CaseId::Line8 => i64::try_from(v - u)
                    .map_err(|_| Failure::ArithmeticOverflow(Stage::Admission))?,
                CaseId::Cycles8 => {
                    let cycle = u / 4 == v / 4 && (v == u + 1 || (u % 4 == 0 && v % 4 == 3));
                    if cycle { 1 } else { 8 }
                }
                CaseId::Zero3 => 0,
            };
            packed.push(cost);
        }
    }
    validate_conversion(id, &packed, meter)?;
    let mut seed = meter.reserve(Stage::Seed, n)?;
    for v in 0..n {
        meter.charge(Stage::Seed, 1)?;
        seed.push(v);
    }
    Ok(Case { id, packed, seed })
}

/// Separate dense construction: coordinates/integer square root for the line,
/// explicit cycle-edge insertion for F7, and a full zero matrix for E0.
/// Its result is used only for exact conversion equality, never as a solver fact.
pub fn validate_conversion(id: CaseId, packed: &[i64], meter: &mut Meter) -> Result<(), Failure> {
    let n = id.n();
    if packed.len() != n * (n - 1) / 2 {
        return Err(Failure::Malformed("registered pair extent"));
    }
    let mut dense = meter.filled(Stage::Admission, n * n, 0i64)?;
    match id {
        CaseId::Line8 => {
            let coordinates = [0i64, 1, 2, 3, 4, 5, 6, 7];
            for u in 0..n {
                for v in 0..n {
                    meter.charge(Stage::Admission, 1)?;
                    let delta = coordinates[u] - coordinates[v];
                    let square = delta * delta;
                    let mut d = 0i64;
                    while d * d < square {
                        meter.charge(Stage::Admission, 1)?;
                        d += 1;
                    }
                    dense[u * n + v] = d;
                }
            }
        }
        CaseId::Cycles8 => {
            for u in 0..n {
                for v in 0..n {
                    meter.charge(Stage::Admission, 1)?;
                    if u != v {
                        dense[u * n + v] = 8;
                    }
                }
            }
            for (u, v) in [
                (0, 1),
                (1, 2),
                (2, 3),
                (3, 0),
                (4, 5),
                (5, 6),
                (6, 7),
                (7, 4),
            ] {
                meter.charge(Stage::Admission, 2)?;
                dense[u * n + v] = 1;
                dense[v * n + u] = 1;
            }
        }
        CaseId::Zero3 => {}
    }
    let mut k = 0;
    for u in 0..n {
        for v in u + 1..n {
            meter.charge(Stage::Admission, 1)?;
            if packed[k] != dense[u * n + v] || dense[u * n + v] != dense[v * n + u] {
                return Err(Failure::Malformed("independent registered conversion"));
            }
            k += 1;
        }
    }
    Ok(())
}
