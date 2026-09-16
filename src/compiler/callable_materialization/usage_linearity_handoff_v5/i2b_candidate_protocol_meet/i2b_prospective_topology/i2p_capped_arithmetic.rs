use std::fmt;

pub const C: u64 = 12_582_912;
pub const T: u64 = C + 1;
pub const M: u64 = 1_048_576;

/// A nonnegative integer represented exactly through C and by T above C.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cap(u64);

impl Cap {
    pub fn new(value: u64) -> Self {
        Self(value.min(T))
    }

    pub fn value(self) -> u64 {
        self.0
    }

    pub fn add(self, other: Self) -> Self {
        Self(add_at(T, self.0, other.0))
    }

    pub fn mul(self, other: Self) -> Self {
        Self(mul_at(T, self.0, other.0))
    }

    pub fn min(self, other: Self) -> Self {
        Self(self.0.min(other.0))
    }

    pub fn max(self, other: Self) -> Self {
        Self(self.0.max(other.0))
    }

    pub fn pow2(exponent: u64) -> Self {
        Self(pow2_at(T, exponent))
    }
}

/// Error returned when a caller supplies a value that is not an exact h <= M.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidHistoryValue {
    value: u64,
}

impl InvalidHistoryValue {
    pub fn value(self) -> u64 {
        self.value
    }
}

impl fmt::Display for InvalidHistoryValue {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "history value {} exceeds M={M}", self.value)
    }
}

impl std::error::Error for InvalidHistoryValue {}

fn add_at(limit: u64, left: u64, right: u64) -> u64 {
    let left = left.min(limit);
    let right = right.min(limit);
    if right >= limit - left {
        limit
    } else {
        left + right
    }
}

fn mul_at(limit: u64, left: u64, right: u64) -> u64 {
    let left = left.min(limit);
    let right = right.min(limit);
    // Test zero before treating a threshold value as absorbing.
    if left == 0 || right == 0 {
        return 0;
    }
    if left > (limit - 1) / right {
        limit
    } else {
        left * right
    }
}

fn pow2_at(limit: u64, exponent: u64) -> u64 {
    if limit == 0 {
        return 0;
    }
    let mut value = 1_u64.min(limit);
    let mut remaining = exponent;
    while remaining != 0 {
        if value > (limit - 1) / 2 {
            return limit;
        }
        value *= 2;
        remaining -= 1;
    }
    value
}

/// Return exactly min(M, H) for the original nonnegative history expression.
pub fn history(nodes: u64, q: u64, explicit: u64, free: u64, constructions: u64) -> u64 {
    // Threshold arithmetic is exact after min(M, _) for this monotone rewrite:
    // H = nodes * B * (B + 1 + 2*G).
    let explicit_plus_one = add_at(M, explicit, 1);
    let generation = mul_at(M, mul_at(M, q, explicit_plus_one), pow2_at(M, free));
    let breadth = mul_at(M, generation, constructions);
    let bracket = add_at(M, add_at(M, breadth, 1), mul_at(M, 2, generation));
    mul_at(M, mul_at(M, nodes, breadth), bracket)
}

/// Return min(T, R), rejecting an h that is not known exactly within [0, M].
pub fn reconstruction(prior: u64, h: u64, k: u64) -> Result<Cap, InvalidHistoryValue> {
    if h > M {
        return Err(InvalidHistoryValue { value: h });
    }
    let h = Cap::new(h);
    // min(prior, M-h)+4h = min(prior+4h, M+3h), avoiding subtraction.
    let retained = Cap::new(prior)
        .add(Cap::new(4).mul(h))
        .min(Cap::new(M).add(Cap::new(3).mul(h)));
    Ok(retained.add(Cap::new(2).mul(h.max(Cap::new(k)))))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn original_history_small(
        nodes: u64,
        q: u64,
        explicit: u64,
        free: u32,
        constructions: u64,
    ) -> u64 {
        let generation = u128::from(q) * (u128::from(explicit) + 1) * (1_u128 << free);
        let breadth = generation * u128::from(constructions);
        let raw = 2 * u128::from(nodes) * (breadth * (breadth + 1) / 2 + generation * breadth);
        raw.min(u128::from(M)) as u64
    }

    #[test]
    fn cap_boundaries_are_exact_through_c() {
        assert_eq!(Cap::new(C).value(), C);
        assert_eq!(Cap::new(T).value(), T);
        assert_eq!(Cap::new(u64::MAX).value(), T);
        assert_eq!(Cap::new(C).add(Cap::new(0)).value(), C);
        assert_eq!(Cap::new(C).add(Cap::new(1)).value(), T);
        assert_eq!(Cap::new(C / 2).mul(Cap::new(2)).value(), C);
        assert_eq!(Cap::new(C).mul(Cap::new(2)).value(), T);
    }

    #[test]
    fn zero_factor_survives_a_huge_capped_operand() {
        assert_eq!(Cap::new(0).mul(Cap::new(u64::MAX)).value(), 0);
        assert_eq!(history(u64::MAX, u64::MAX, u64::MAX, u64::MAX, 0), 0);
        assert_eq!(history(0, u64::MAX, u64::MAX, u64::MAX, u64::MAX), 0);
    }

    #[test]
    fn huge_pow2_terminates_at_the_threshold() {
        assert_eq!(Cap::pow2(0).value(), 1);
        assert_eq!(Cap::pow2(23).value(), 8_388_608);
        assert_eq!(Cap::pow2(24).value(), T);
        assert_eq!(Cap::pow2(u64::MAX).value(), T);
    }

    #[test]
    fn history_matches_original_finite_expression() {
        for nodes in 0..=4 {
            for q in 0..=4 {
                for explicit in 0..=4 {
                    for free in 0..=8 {
                        for constructions in 0..=4 {
                            assert_eq!(
                                history(nodes, q, explicit, free, constructions),
                                original_history_small(
                                    nodes,
                                    q,
                                    explicit,
                                    free as u32,
                                    constructions
                                )
                            );
                        }
                    }
                }
            }
        }
        assert_eq!(history(1, 1, 0, 0, 1), 4);
        assert_eq!(history(1, 1, 0, 9, 1), 786_944);
        assert_eq!(history(1, 1, 0, 10, 1), M);
        assert_eq!(history(1, 1, 0, u64::MAX, 1), M);
    }

    #[test]
    fn reconstruction_checks_h_and_preserves_coupled_boundaries() {
        assert_eq!(reconstruction(0, M, M).unwrap().value(), 6 * M);
        assert_eq!(
            reconstruction(u64::MAX, M - 1, 0).unwrap().value(),
            6 * M - 5
        );
        assert_eq!(reconstruction(0, 0, u64::MAX).unwrap().value(), T);
        let error = reconstruction(0, M + 1, 0).unwrap_err();
        assert_eq!(error.value(), M + 1);
    }
}
