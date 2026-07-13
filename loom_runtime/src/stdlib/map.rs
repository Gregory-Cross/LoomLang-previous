// loom_runtime/src/stdlib/map.rs
// Phase 16: Map FFI - HashMap<String, i64> for Symbol Tables
// Provides O(1) lookups for compiler symbol tables

use std::collections::HashMap;
use std::ffi::CStr;
use std::os::raw::c_char;
use super::primitives::LoomString;

/// Phase 16: String-keyed map for symbol tables
/// Uses Rust's HashMap for O(1) performance
pub type StringMap = HashMap<String, i64>;

/// Helper: Convert LoomString pointer to Rust String
/// Safety: Caller must ensure loom_str_ptr is valid
unsafe fn loomstring_to_rust_string(loom_str_ptr: *const LoomString) -> Option<String> {
    if loom_str_ptr.is_null() {
        return None;
    }

    let loom_str = &*loom_str_ptr;
    // Use LoomString's built-in to_rust() method
    Some(loom_str.to_rust())
}

/// Create a new empty string-keyed map
#[no_mangle]
pub extern "C" fn loom_map_str_new() -> *mut StringMap {
    Box::into_raw(Box::new(HashMap::new()))
}

/// Insert a key-value pair into the map
/// Returns 1 if this is a new key, 0 if it replaced an existing value
#[no_mangle]
pub extern "C" fn loom_map_str_insert(
    map_ptr: *mut StringMap,
    key_ptr: *const LoomString,
    value: i64
) -> i64 {
    if map_ptr.is_null() || key_ptr.is_null() {
        return 0; // Error: null pointer
    }

    unsafe {
        let map = &mut *map_ptr;

        // Convert LoomString to Rust String
        if let Some(key) = loomstring_to_rust_string(key_ptr) {
            // Insert returns None if key is new, Some(old_value) if replacing
            let is_new = map.insert(key, value).is_none();
            if is_new { 1 } else { 0 }
        } else {
            0 // Error: invalid string
        }
    }
}

/// Get a value from the map by key
/// Returns the value if found, 0 if not found (ambiguous with stored 0)
/// Use loom_map_str_contains to disambiguate
#[no_mangle]
pub extern "C" fn loom_map_str_get(
    map_ptr: *const StringMap,
    key_ptr: *const LoomString
) -> i64 {
    if map_ptr.is_null() || key_ptr.is_null() {
        return 0; // Error: null pointer
    }

    unsafe {
        let map = &*map_ptr;

        if let Some(key) = loomstring_to_rust_string(key_ptr) {
            map.get(&key).copied().unwrap_or(0)
        } else {
            0 // Error: invalid string
        }
    }
}

/// Check if the map contains a key
/// Returns 1 if key exists, 0 if not
#[no_mangle]
pub extern "C" fn loom_map_str_contains(
    map_ptr: *const StringMap,
    key_ptr: *const LoomString
) -> i64 {
    if map_ptr.is_null() || key_ptr.is_null() {
        return 0;
    }

    unsafe {
        let map = &*map_ptr;

        if let Some(key) = loomstring_to_rust_string(key_ptr) {
            if map.contains_key(&key) { 1 } else { 0 }
        } else {
            0
        }
    }
}

/// Remove a key from the map
/// Returns the old value if the key existed, 0 otherwise
#[no_mangle]
pub extern "C" fn loom_map_str_remove(
    map_ptr: *mut StringMap,
    key_ptr: *const LoomString
) -> i64 {
    if map_ptr.is_null() || key_ptr.is_null() {
        return 0;
    }

    unsafe {
        let map = &mut *map_ptr;

        if let Some(key) = loomstring_to_rust_string(key_ptr) {
            map.remove(&key).unwrap_or(0)
        } else {
            0
        }
    }
}

/// Get the number of entries in the map
#[no_mangle]
pub extern "C" fn loom_map_str_size(map_ptr: *const StringMap) -> i64 {
    if map_ptr.is_null() {
        return 0;
    }

    unsafe {
        let map = &*map_ptr;
        map.len() as i64
    }
}

/// Free the map
/// Safety: Caller must not use map_ptr after calling this
#[no_mangle]
pub extern "C" fn loom_map_str_free(map_ptr: *mut StringMap) {
    if !map_ptr.is_null() {
        unsafe {
            drop(Box::from_raw(map_ptr));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_loomstring(s: &str) -> LoomString {
        // Use LoomString's from_rust() method
        LoomString::from_rust(s)
    }

    #[test]
    fn test_map_basic_operations() {
        unsafe {
            let map = loom_map_str_new();
            assert!(!map.is_null());

            // Test insert
            let key1 = create_test_loomstring("x");
            let result = loom_map_str_insert(map, &key1, 42);
            assert_eq!(result, 1); // New key

            // Test get
            let value = loom_map_str_get(map, &key1);
            assert_eq!(value, 42);

            // Test contains
            let exists = loom_map_str_contains(map, &key1);
            assert_eq!(exists, 1);

            let key2 = create_test_loomstring("y");
            let exists2 = loom_map_str_contains(map, &key2);
            assert_eq!(exists2, 0);

            // Test size
            let size = loom_map_str_size(map);
            assert_eq!(size, 1);

            // Test remove
            let removed = loom_map_str_remove(map, &key1);
            assert_eq!(removed, 42);

            let size_after = loom_map_str_size(map);
            assert_eq!(size_after, 0);

            // Cleanup
            loom_map_str_free(map);
            // Note: LoomStrings will be freed automatically when they go out of scope
            // since from_rust() creates owned strings
        }
    }

    #[test]
    fn test_map_multiple_entries() {
        unsafe {
            let map = loom_map_str_new();

            // Insert multiple entries
            let entries = vec![
                ("var1", 10),
                ("var2", 20),
                ("var3", 30),
            ];

            let keys: Vec<LoomString> = entries.iter()
                .map(|(k, _)| create_test_loomstring(k))
                .collect();

            for (i, (_, v)) in entries.iter().enumerate() {
                loom_map_str_insert(map, &keys[i], *v);
            }

            // Check size
            assert_eq!(loom_map_str_size(map), 3);

            // Verify all values
            for (i, (_, expected_v)) in entries.iter().enumerate() {
                let actual_v = loom_map_str_get(map, &keys[i]);
                assert_eq!(actual_v, *expected_v);
            }

            // Cleanup
            loom_map_str_free(map);
            // Note: LoomStrings in keys vector will be freed automatically
        }
    }
}