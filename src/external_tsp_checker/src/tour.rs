//! Own full original-domain feasible-tour check.
use crate::meter::Meter;
use crate::model::{Check, Failure, Matrix, Rational, Rejected, TourCertificate};

pub fn check(matrix: &Matrix, certificate: &TourCertificate, meter: &mut Meter) -> Check<Rational> {
    meter.scoped(|meter| {
        meter.step("tour-length")?;
        let n = matrix.len();
        let closing_len = n.checked_add(1).ok_or_else(Failure::arithmetic)?;
        if certificate.closed_order.len() != closing_len
            || certificate.closed_order.first() != certificate.closed_order.last()
        {
            return Err(Failure::reject(Rejected::TourInvalid));
        }
        let mut visited = meter.filled(n, false, "tour-visited")?;
        let mut cost = 0_i128;
        for i in 0..n {
            meter.step("tour-city")?;
            let city = certificate.closed_order[i];
            if city >= n || visited[city] {
                return Err(Failure::reject(Rejected::TourInvalid));
            }
            visited[city] = true;
            let next = certificate.closed_order[i + 1];
            if next >= n || next == city {
                return Err(Failure::reject(Rejected::TourInvalid));
            }
            meter.step("tour-cost")?;
            cost = cost
                .checked_add(matrix.edge(city, next)?)
                .ok_or_else(Failure::arithmetic)?;
        }
        meter.step("tour-claim")?;
        let value = Rational::new(cost, 1)?;
        if !value.equivalent(certificate.claimed)? {
            return Err(Failure::reject(Rejected::ClaimValueMismatch));
        }
        Ok(value)
    })
}
