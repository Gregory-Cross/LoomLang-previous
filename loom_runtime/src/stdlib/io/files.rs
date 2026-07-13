// loom_runtime/src/stdlib/io/files.rs
// Phase 16: File I/O FFI - readFile/writeFile for Compiler Self-Hosting
// Provides minimal file operations needed to read source files

use std::fs;
use std::path::Path;
use super::super::primitives::LoomString;

/// Read entire file as string
/// Args: path (LoomString pointer)
/// Returns: *mut LoomString (file contents) or null on error
#[no_mangle]
pub extern "C" fn loom_read_file(path_ptr: *const LoomString) -> *mut LoomString {
    if path_ptr.is_null() {
        return std::ptr::null_mut();
    }

    unsafe {
        let path_loom = &*path_ptr;
        let path_str = path_loom.to_rust();

        // Read file
        match fs::read_to_string(&path_str) {
            Ok(contents) => {
                // Convert contents to LoomString
                let result = LoomString::from_rust(&contents);
                Box::into_raw(Box::new(result))
            }
            Err(e) => {
                eprintln!("loom_read_file error: Failed to read '{}': {}", path_str, e);
                std::ptr::null_mut()
            }
        }
    }
}

/// Write string to file
/// Args: path (LoomString pointer), content (LoomString pointer)
/// Returns: 1 on success, 0 on error
#[no_mangle]
pub extern "C" fn loom_write_file(
    path_ptr: *const LoomString,
    content_ptr: *const LoomString
) -> i64 {
    if path_ptr.is_null() || content_ptr.is_null() {
        return 0;
    }

    unsafe {
        let path_loom = &*path_ptr;
        let content_loom = &*content_ptr;

        let path_str = path_loom.to_rust();
        let content_str = content_loom.to_rust();

        // Write file
        match fs::write(&path_str, content_str.as_bytes()) {
            Ok(_) => 1,
            Err(e) => {
                eprintln!("loom_write_file error: Failed to write '{}': {}", path_str, e);
                0
            }
        }
    }
}

/// Check if file exists
/// Args: path (LoomString pointer)
/// Returns: 1 if exists, 0 if not
#[no_mangle]
pub extern "C" fn loom_file_exists(path_ptr: *const LoomString) -> i64 {
    if path_ptr.is_null() {
        return 0;
    }

    unsafe {
        let path_loom = &*path_ptr;
        let path_str = path_loom.to_rust();
        let path = Path::new(&path_str);

        if path.exists() && path.is_file() {
            1
        } else {
            0
        }
    }
}

/// Get file size in bytes
/// Args: path (LoomString pointer)
/// Returns: file size in bytes, or -1 on error
#[no_mangle]
pub extern "C" fn loom_file_size(path_ptr: *const LoomString) -> i64 {
    if path_ptr.is_null() {
        return -1;
    }

    unsafe {
        let path_loom = &*path_ptr;
        let path_str = path_loom.to_rust();

        match fs::metadata(&path_str) {
            Ok(metadata) => metadata.len() as i64,
            Err(_) => -1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn create_test_path(filename: &str) -> PathBuf {
        let mut path = std::env::temp_dir();
        path.push(format!("loom_test_{}", filename));
        path
    }

    #[test]
    fn test_write_and_read_file() {
        let test_path = create_test_path("write_read.txt");
        let test_content = "Hello, Loom!";

        // Cleanup if exists
        let _ = fs::remove_file(&test_path);

        unsafe {
            let path_loom = LoomString::from_rust(test_path.to_str().unwrap());
            let content_loom = LoomString::from_rust(test_content);

            // Write file
            let write_result = loom_write_file(&path_loom, &content_loom);
            assert_eq!(write_result, 1, "Write should succeed");

            // Read file
            let read_result_ptr = loom_read_file(&path_loom);
            assert!(!read_result_ptr.is_null(), "Read should return non-null");

            let read_result = &*read_result_ptr;
            let read_content = read_result.to_rust();
            assert_eq!(read_content, test_content, "Content should match");

            // Cleanup
            drop(Box::from_raw(read_result_ptr));
            let _ = fs::remove_file(&test_path);
        }
    }

    #[test]
    fn test_file_exists() {
        let test_path = create_test_path("exists.txt");

        // Cleanup if exists
        let _ = fs::remove_file(&test_path);

        unsafe {
            let path_loom = LoomString::from_rust(test_path.to_str().unwrap());

            // Should not exist initially
            let exists1 = loom_file_exists(&path_loom);
            assert_eq!(exists1, 0, "File should not exist initially");

            // Create file
            let content_loom = LoomString::from_rust("test");
            loom_write_file(&path_loom, &content_loom);

            // Should exist now
            let exists2 = loom_file_exists(&path_loom);
            assert_eq!(exists2, 1, "File should exist after write");

            // Cleanup
            let _ = fs::remove_file(&test_path);
        }
    }

    #[test]
    fn test_file_size() {
        let test_path = create_test_path("size.txt");
        let test_content = "12345";

        // Cleanup if exists
        let _ = fs::remove_file(&test_path);

        unsafe {
            let path_loom = LoomString::from_rust(test_path.to_str().unwrap());
            let content_loom = LoomString::from_rust(test_content);

            // Write file
            loom_write_file(&path_loom, &content_loom);

            // Check size
            let size = loom_file_size(&path_loom);
            assert_eq!(size, 5, "File size should be 5 bytes");

            // Cleanup
            let _ = fs::remove_file(&test_path);
        }
    }

    #[test]
    fn test_read_nonexistent_file() {
        unsafe {
            let path_loom = LoomString::from_rust("/nonexistent/path/file.txt");

            let result = loom_read_file(&path_loom);
            assert!(result.is_null(), "Reading nonexistent file should return null");
        }
    }

    #[test]
    fn test_write_invalid_path() {
        unsafe {
            // Try to write to invalid path (assuming this directory doesn't exist)
            let path_loom = LoomString::from_rust("/invalid/nonexistent/directory/file.txt");
            let content_loom = LoomString::from_rust("test");

            let result = loom_write_file(&path_loom, &content_loom);
            assert_eq!(result, 0, "Writing to invalid path should return 0");
        }
    }
}