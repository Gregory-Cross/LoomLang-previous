// src/compiler/value.rs
// Compiler Value System - Unified runtime representation
//
// Week 4 Day 4: Universal value type for both program execution and law verification
// - Concrete values: Bool, Int, Rational
// - Symbolic values: Variables and unevaluated expressions
// - Supports partial evaluation and symbolic execution

use std::fmt;

/// Unified value representation for Loom runtime
///
/// This enum represents values during:
/// - Program execution (SemanticNavigator)
/// - Law verification (SemanticNavigator)
/// - Symbolic reasoning (partial evaluation)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Value {
    /// Boolean value
    Bool(bool),

    /// Integer value (arbitrary precision in future)
    Int(i64),

    /// Rational number (numerator, denominator)
    Rational(i64, i64),

    /// Symbolic variable (unbound identifier)
    /// Used in law verification: forall x. P(x) keeps x as Symbolic("x")
    Symbolic(String),
    // Future extension: SymbolicExpr(PCGNodeId) for compositional reasoning
    // For now, we canonicalize to Symbolic(String) for simplicity
}

impl Value {
    /// Check if value is concrete (not symbolic)
    pub fn is_concrete(&self) -> bool {
        !matches!(self, Value::Symbolic(_))
    }

    /// Check if value is symbolic
    pub fn is_symbolic(&self) -> bool {
        matches!(self, Value::Symbolic(_))
    }

    /// Try to extract boolean value
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Value::Bool(b) => Some(*b),
            _ => None,
        }
    }

    /// Try to extract integer value
    pub fn as_int(&self) -> Option<i64> {
        match self {
            Value::Int(i) => Some(*i),
            _ => None,
        }
    }

    /// Try to extract rational value
    pub fn as_rational(&self) -> Option<(i64, i64)> {
        match self {
            Value::Rational(n, d) => Some((*n, *d)),
            _ => None,
        }
    }

    /// Check if this is true
    pub fn is_true(&self) -> bool {
        matches!(self, Value::Bool(true))
    }

    /// Check if this is false
    pub fn is_false(&self) -> bool {
        matches!(self, Value::Bool(false))
    }

    /// Create a normalized rational (panics on zero denominator)
    ///
    /// For production code that needs error handling, use `try_rational()` instead.
    /// This method is kept for backwards compatibility and test code convenience.
    pub fn rational(numerator: i64, denominator: i64) -> Self {
        Self::try_rational(numerator, denominator)
            .expect("Division by zero: denominator cannot be zero in rational number")
    }

    /// Try to create a normalized rational, returning an error on zero denominator
    ///
    /// This is the preferred method for production code paths where division by zero
    /// should be handled gracefully rather than panicking.
    pub fn try_rational(numerator: i64, denominator: i64) -> Result<Self, String> {
        if denominator == 0 {
            return Err(
                "Division by zero: denominator cannot be zero in rational number".to_string(),
            );
        }

        // Normalize sign (denominator always positive)
        let (n, d) = if denominator < 0 {
            (-numerator, -denominator)
        } else {
            (numerator, denominator)
        };

        // Simplify by GCD
        let g = gcd(n.abs(), d);
        Ok(Value::Rational(n / g, d / g))
    }
}

/// Greatest common divisor (Euclidean algorithm)
fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Bool(b) => write!(f, "{}", b),
            Value::Int(i) => write!(f, "{}", i),
            Value::Rational(n, d) => {
                if *d == 1 {
                    write!(f, "{}", n)
                } else {
                    write!(f, "{}/{}", n, d)
                }
            }
            Value::Symbolic(s) => write!(f, "{}", s),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_value_creation() {
        let v1 = Value::Bool(true);
        let v2 = Value::Int(42);
        let v3 = Value::rational(3, 4);
        let v4 = Value::Symbolic("x".to_string());

        assert!(v1.is_concrete());
        assert!(v2.is_concrete());
        assert!(v3.is_concrete());
        assert!(v4.is_symbolic());
    }

    #[test]
    fn test_value_equality() {
        let v1 = Value::Int(5);
        let v2 = Value::Int(5);
        let v3 = Value::Int(6);

        assert_eq!(v1, v2);
        assert_ne!(v1, v3);
    }

    #[test]
    fn test_rational_normalization() {
        let r1 = Value::rational(6, 8);
        let r2 = Value::rational(3, 4);

        assert_eq!(r1, r2); // 6/8 == 3/4 after normalization
    }

    #[test]
    fn test_rational_negative() {
        let r1 = Value::rational(-3, 4);
        let r2 = Value::rational(3, -4);

        assert_eq!(r1, r2); // Both should be -3/4
    }

    #[test]
    fn test_boolean_checks() {
        let t = Value::Bool(true);
        let f = Value::Bool(false);

        assert!(t.is_true());
        assert!(!t.is_false());
        assert!(f.is_false());
        assert!(!f.is_true());
    }

    #[test]
    fn test_as_methods() {
        let b = Value::Bool(true);
        let i = Value::Int(42);
        let r = Value::rational(3, 4);

        assert_eq!(b.as_bool(), Some(true));
        assert_eq!(i.as_int(), Some(42));
        assert_eq!(r.as_rational(), Some((3, 4)));

        assert_eq!(b.as_int(), None);
        assert_eq!(i.as_bool(), None);
    }

    #[test]
    fn test_display() {
        assert_eq!(format!("{}", Value::Bool(true)), "true");
        assert_eq!(format!("{}", Value::Int(42)), "42");
        assert_eq!(format!("{}", Value::rational(3, 4)), "3/4");
        assert_eq!(format!("{}", Value::rational(8, 2)), "4"); // Simplified to integer
        assert_eq!(format!("{}", Value::Symbolic("x".to_string())), "x");
    }
}
