// loom_runtime/src/stdlib/primitives.rs
// Primitive type FFI operations (Int, Bool, String, Rational)
//
// P0 Critical - Week 11 Days 2-3

use std::ffi::{CStr, CString};
use std::os::raw::c_char;

// ============================================================================
// Type Definitions
// ============================================================================

/// Loom String representation (UTF-8)
///
/// Week 21 NICE-2: Optimized to avoid unnecessary heap copies for literals.
/// Literals point directly into static data section (is_owned=false).
/// Concatenated/computed strings are heap-allocated (is_owned=true).
#[repr(C)]
pub struct LoomString {
    data: *mut c_char,
    len: usize,
    is_owned: bool,
}

impl LoomString {
    /// Create an owned LoomString from a Rust string (heap-allocated)
    pub fn from_rust(s: &str) -> Self {
        let c_string = CString::new(s).expect("CString::new failed");
        let len = s.len();
        LoomString {
            data: c_string.into_raw(),
            len,
            is_owned: true,
        }
    }

    /// Create a borrowed LoomString from static data (zero-copy)
    ///
    /// Week 21 NICE-2: Literals point directly into static data section.
    /// No heap allocation, no copy. The caller must ensure the data pointer
    /// remains valid for the lifetime of this LoomString.
    pub fn from_static(data: *const c_char, len: usize) -> Self {
        LoomString {
            data: data as *mut c_char, // Cast away const (safe - we won't modify)
            len,
            is_owned: false,
        }
    }

    pub fn to_rust(&self) -> String {
        unsafe {
            let c_str = CStr::from_ptr(self.data);
            c_str.to_string_lossy().into_owned()
        }
    }
}

/// Loom Rational representation (numerator, denominator)
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoomRational {
    pub num: i64,
    pub den: i64,
}

// ============================================================================
// Int Operations (P0)
// ============================================================================

#[unsafe(no_mangle)]
pub extern "C" fn builtin_int_add(a: i64, b: i64) -> i64 {
    a.wrapping_add(b)
}

#[unsafe(no_mangle)]
pub extern "C" fn builtin_int_sub(a: i64, b: i64) -> i64 {
    a.wrapping_sub(b)
}

#[unsafe(no_mangle)]
pub extern "C" fn builtin_int_mul(a: i64, b: i64) -> i64 {
    a.wrapping_mul(b)
}

#[unsafe(no_mangle)]
pub extern "C" fn builtin_int_div(a: i64, b: i64) -> i64 {
    if b == 0 {
        panic!("Division by zero");
    }
    a / b
}

#[unsafe(no_mangle)]
pub extern "C" fn builtin_int_mod(a: i64, b: i64) -> i64 {
    if b == 0 {
        panic!("Modulo by zero");
    }
    a % b
}

// ============================================================================
// Bitwise Operations
// ============================================================================

#[unsafe(no_mangle)]
pub extern "C" fn builtin_int_and(a: i64, b: i64) -> i64 {
    a & b
}

#[unsafe(no_mangle)]
pub extern "C" fn builtin_int_or(a: i64, b: i64) -> i64 {
    a | b
}

#[unsafe(no_mangle)]
pub extern "C" fn builtin_int_xor(a: i64, b: i64) -> i64 {
    a ^ b
}

#[unsafe(no_mangle)]
pub extern "C" fn builtin_int_not(a: i64) -> i64 {
    !a
}

#[unsafe(no_mangle)]
pub extern "C" fn builtin_int_shl(a: i64, b: i64) -> i64 {
    a << b
}

#[unsafe(no_mangle)]
pub extern "C" fn builtin_int_shr(a: i64, b: i64) -> i64 {
    a >> b
}

#[unsafe(no_mangle)]
pub extern "C" fn builtin_int_is_odd(n: i64) -> bool {
    (n & 1) == 1
}

#[unsafe(no_mangle)]
pub extern "C" fn builtin_int_is_even(n: i64) -> bool {
    (n & 1) == 0
}

// ============================================================================
// Bool Operations (P0)
// ============================================================================

#[unsafe(no_mangle)]
pub extern "C" fn builtin_bool_and(a: bool, b: bool) -> bool {
    a && b
}

#[unsafe(no_mangle)]
pub extern "C" fn builtin_bool_or(a: bool, b: bool) -> bool {
    a || b
}

#[unsafe(no_mangle)]
pub extern "C" fn builtin_bool_not(a: bool) -> bool {
    !a
}

// ============================================================================
// String Operations (P0)
// ============================================================================

/// Create string from compile-time literal (ptr, len) - caller owns
/// Used by compiler for string literal codegen
#[unsafe(no_mangle)]
/// Create a LoomString from a static literal (zero-copy optimization)
///
/// Week 21 NICE-2: Literals are stored in the static data section of the binary.
/// Instead of copying to heap via CString, we create a borrowed LoomString that
/// points directly into static data. No allocation, no copy.
#[unsafe(no_mangle)]
pub extern "C" fn string_from_literal(data: *const c_char, len: i64) -> *mut LoomString {
    unsafe {
        if data.is_null() {
            return string_empty();
        }
        // Zero-copy: point directly into static data section
        Box::into_raw(Box::new(LoomString::from_static(data, len as usize)))
    }
}

/// Create empty string (caller owns)
#[unsafe(no_mangle)]
pub extern "C" fn string_empty() -> *mut LoomString {
    Box::into_raw(Box::new(LoomString::from_rust("")))
}

/// Get string length (borrow)
#[unsafe(no_mangle)]
pub extern "C" fn string_length(s: *const LoomString) -> i64 {
    unsafe { (*s).len as i64 }
}

/// Concatenate two strings (borrows both, returns new - caller owns)
#[unsafe(no_mangle)]
pub extern "C" fn string_concat(a: *const LoomString, b: *const LoomString) -> *mut LoomString {
    unsafe {
        let a_str = (*a).to_rust();
        let b_str = (*b).to_rust();
        let result = format!("{}{}", a_str, b_str);
        Box::into_raw(Box::new(LoomString::from_rust(&result)))
    }
}

/// Free a Loom string (takes ownership)
#[unsafe(no_mangle)]
/// Free a LoomString
///
/// Week 21 NICE-2: Only frees the data pointer if is_owned=true.
/// Borrowed strings (literals) are not freed since they point into static data.
#[unsafe(no_mangle)]
pub extern "C" fn string_free(s: *mut LoomString) {
    if !s.is_null() {
        unsafe {
            let loom_str = Box::from_raw(s);
            // Only free the inner C string if it's owned (heap-allocated)
            if loom_str.is_owned && !loom_str.data.is_null() {
                let _ = CString::from_raw(loom_str.data);
            }
            // The Box itself is always freed (contains is_owned metadata)
        }
    }
}

// ============================================================================
// Phase 16: String Operations for Lexing (charAt, substring, equals)
// ============================================================================

/// Get character at index (as i64 - ASCII/Unicode codepoint)
/// Returns -1 if index out of bounds or error
#[unsafe(no_mangle)]
pub extern "C" fn string_char_at(s: *const LoomString, index: i64) -> i64 {
    if s.is_null() || index < 0 {
        return -1;
    }

    unsafe {
        let loom_str = &*s;
        let rust_str = loom_str.to_rust();

        // Get character at byte index
        // Note: This assumes UTF-8, but for lexing ASCII source files this works
        if (index as usize) < rust_str.len() {
            let bytes = rust_str.as_bytes();
            bytes[index as usize] as i64
        } else {
            -1 // Out of bounds
        }
    }
}

/// Extract substring from start index (inclusive) to end index (exclusive)
/// Returns null if indices are invalid
#[unsafe(no_mangle)]
pub extern "C" fn string_substring(s: *const LoomString, start: i64, end: i64) -> *mut LoomString {
    if s.is_null() || start < 0 || end < start {
        return std::ptr::null_mut();
    }

    unsafe {
        let loom_str = &*s;
        let rust_str = loom_str.to_rust();

        let start_idx = start as usize;
        let end_idx = end as usize;

        // Bounds check
        if start_idx > rust_str.len() || end_idx > rust_str.len() {
            return std::ptr::null_mut();
        }

        // Extract substring
        let substring = &rust_str[start_idx..end_idx];
        let result = LoomString::from_rust(substring);
        Box::into_raw(Box::new(result))
    }
}

/// Compare two strings for equality
/// Returns 1 if equal, 0 if not equal or error
#[unsafe(no_mangle)]
pub extern "C" fn string_equals(a: *const LoomString, b: *const LoomString) -> i64 {
    if a.is_null() || b.is_null() {
        return 0;
    }

    unsafe {
        let str_a = &*a;
        let str_b = &*b;

        let rust_a = str_a.to_rust();
        let rust_b = str_b.to_rust();

        if rust_a == rust_b { 1 } else { 0 }
    }
}

// ============================================================================
// String Building Operations (Phase 16.5 - for error message construction)
// ============================================================================
// Note: string_concat already exists at line 200

/// Convert an integer to a string
/// Returns a new LoomString containing the decimal representation of n
///
/// # Example
/// ```loom
/// let{line_num, 42},
///   let{msg, string_concat{"Error at line ", int_to_string{line_num}},
///     loom_panic{msg}}}  // Panics with "Error at line 42"
/// ```
#[unsafe(no_mangle)]
pub extern "C" fn int_to_string(n: i64) -> *mut LoomString {
    let s = n.to_string();
    Box::into_raw(Box::new(LoomString::from_rust(&s)))
}

/// Create a single-character string from a character code
/// Returns a new LoomString containing one character
/// Returns null if ch is not a valid Unicode code point
///
/// # Example
/// ```loom
/// let{ch, 65},  // ASCII 'A'
///   let{str, string_from_char{ch},
///     loom_print{str}}}  // Prints "A"
/// ```
#[unsafe(no_mangle)]
pub extern "C" fn string_from_char(ch: i64) -> *mut LoomString {
    // Validate that ch is a valid Unicode scalar value
    if ch < 0 || ch > 0x10FFFF {
        return std::ptr::null_mut();
    }

    // Try to convert to char
    match char::from_u32(ch as u32) {
        Some(c) => {
            let s = c.to_string();
            Box::into_raw(Box::new(LoomString::from_rust(&s)))
        }
        None => std::ptr::null_mut(),
    }
}

// ============================================================================
// Rational Operations (P1 - defer if needed)
// ============================================================================

#[unsafe(no_mangle)]
pub extern "C" fn builtin_rational_add(a: LoomRational, b: LoomRational) -> LoomRational {
    // a/b + c/d = (ad + bc) / (bd)
    let num = a.num * b.den + b.num * a.den;
    let den = a.den * b.den;
    LoomRational { num, den }
}

#[unsafe(no_mangle)]
pub extern "C" fn builtin_rational_mul(a: LoomRational, b: LoomRational) -> LoomRational {
    LoomRational {
        num: a.num * b.num,
        den: a.den * b.den,
    }
}

// ============================================================================
// Tests (FFI Prototype Strategy)
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_int_operations() {
        assert_eq!(builtin_int_add(5, 10), 15);
        assert_eq!(builtin_int_sub(10, 3), 7);
        assert_eq!(builtin_int_mul(4, 5), 20);
        assert_eq!(builtin_int_div(20, 4), 5);
    }

    #[test]
    fn test_bool_operations() {
        assert_eq!(builtin_bool_and(true, true), true);
        assert_eq!(builtin_bool_and(true, false), false);
        assert_eq!(builtin_bool_or(false, true), true);
        assert_eq!(builtin_bool_not(true), false);
    }

    #[test]
    fn test_string_operations() {
        let empty = unsafe { &*string_empty() };
        assert_eq!(string_length(empty), 0);
        unsafe { string_free(string_empty()) };

        let a = LoomString::from_rust("Hello, ");
        let b = LoomString::from_rust("world!");

        let result_ptr = string_concat(&a as *const _, &b as *const _);
        let result = unsafe { &*result_ptr };

        assert_eq!(result.to_rust(), "Hello, world!");
        assert_eq!(string_length(result), 13);

        unsafe { string_free(result_ptr) };
    }

    #[test]
    fn test_string_char_at() {
        let s = LoomString::from_rust("Hello");

        // Test valid indices
        assert_eq!(string_char_at(&s, 0), 'H' as i64); // 72
        assert_eq!(string_char_at(&s, 1), 'e' as i64); // 101
        assert_eq!(string_char_at(&s, 4), 'o' as i64); // 111

        // Test out of bounds
        assert_eq!(string_char_at(&s, 5), -1);
        assert_eq!(string_char_at(&s, 100), -1);

        // Test negative index
        assert_eq!(string_char_at(&s, -1), -1);

        // Test null pointer
        assert_eq!(string_char_at(std::ptr::null(), 0), -1);
    }

    #[test]
    fn test_string_substring() {
        let s = LoomString::from_rust("Hello, world!");

        // Test valid substring
        let sub1_ptr = string_substring(&s, 0, 5);
        assert!(!sub1_ptr.is_null());
        unsafe {
            let sub1 = &*sub1_ptr;
            assert_eq!(sub1.to_rust(), "Hello");
            string_free(sub1_ptr);
        }

        // Test middle substring
        let sub2_ptr = string_substring(&s, 7, 12);
        assert!(!sub2_ptr.is_null());
        unsafe {
            let sub2 = &*sub2_ptr;
            assert_eq!(sub2.to_rust(), "world");
            string_free(sub2_ptr);
        }

        // Test empty substring
        let sub3_ptr = string_substring(&s, 5, 5);
        assert!(!sub3_ptr.is_null());
        unsafe {
            let sub3 = &*sub3_ptr;
            assert_eq!(sub3.to_rust(), "");
            string_free(sub3_ptr);
        }

        // Test out of bounds
        assert!(string_substring(&s, 0, 100).is_null());
        assert!(string_substring(&s, 100, 200).is_null());

        // Test invalid range (end < start)
        assert!(string_substring(&s, 5, 2).is_null());

        // Test negative indices
        assert!(string_substring(&s, -1, 5).is_null());

        // Test null pointer
        assert!(string_substring(std::ptr::null(), 0, 5).is_null());
    }

    #[test]
    fn test_string_equals() {
        let a = LoomString::from_rust("Hello");
        let b = LoomString::from_rust("Hello");
        let c = LoomString::from_rust("World");
        let d = LoomString::from_rust("Hello!");

        // Test equal strings
        assert_eq!(string_equals(&a, &b), 1);

        // Test different strings
        assert_eq!(string_equals(&a, &c), 0);

        // Test different lengths
        assert_eq!(string_equals(&a, &d), 0);

        // Test null pointers
        assert_eq!(string_equals(std::ptr::null(), &a), 0);
        assert_eq!(string_equals(&a, std::ptr::null()), 0);
        assert_eq!(string_equals(std::ptr::null(), std::ptr::null()), 0);
    }

    #[test]
    fn test_rational_operations() {
        let half = LoomRational { num: 1, den: 2 };
        let third = LoomRational { num: 1, den: 3 };

        let sum = builtin_rational_add(half, third);
        // 1/2 + 1/3 = 3/6 + 2/6 = 5/6
        assert_eq!(sum.num, 5);
        assert_eq!(sum.den, 6);

        let product = builtin_rational_mul(half, third);
        // 1/2 * 1/3 = 1/6
        assert_eq!(product.num, 1);
        assert_eq!(product.den, 6);
    }
}
