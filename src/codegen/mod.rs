// src/codegen/mod.rs
// src/codegen/mod.rs
// Code Generation Module - Week 7-8 Implementation
#![allow(unsafe_op_in_unsafe_fn)]

// pub mod rust_backend;
// pub mod cranelift_backend;
// pub mod stdlib_ffi;  // Week 11: Standard library FFI declarations
pub mod aot_backend;
pub mod native_jit;

use crate::lir::module::LirModule;
use anyhow::Result;
use std::path::PathBuf;

/// Configuration for code generation and debugging
#[derive(Debug, Clone)]
pub struct CodegenConfig {
    /// If Some, dump the Cranelift IR for each compiled function to this directory
    pub ir_dump_path: Option<PathBuf>,

    /// Linker command to use for AOT compilation (e.g., "gcc", "ld", "link.exe")
    /// If None, will auto-detect based on platform
    pub linker_command: Option<String>,

    /// Additional arguments to pass to the linker
    pub linker_args: Vec<String>,

    /// Path to loom_runtime static library
    /// If None, will search in standard cargo target directories
    pub runtime_lib_path: Option<PathBuf>,

    /// Stack size in bytes for the compiled executable
    /// If None, uses OS default (typically 1MB on Windows, 8MB on Linux)
    /// Set higher (e.g., 16_777_216 for 16MB) for deep recursion
    /// Note: Increases memory usage, opt-in for performance-sensitive apps
    pub stack_size_bytes: Option<usize>,
}

impl Default for CodegenConfig {
    fn default() -> Self {
        Self {
            ir_dump_path: None,
            linker_command: None, // Auto-detect
            linker_args: Vec::new(),
            runtime_lib_path: None, // Auto-detect
            stack_size_bytes: None, // Use OS default
        }
    }
}

impl CodegenConfig {
    /// Get the linker command, using platform default if not specified
    ///
    /// Strategy: Use gcc/clang as a "linker driver" on all platforms.
    /// This is more robust than invoking platform-specific linkers directly,
    /// as gcc knows how to find and invoke the right underlying linker tools.
    pub fn get_linker_command(&self) -> Result<String> {
        if let Some(cmd) = &self.linker_command {
            return Ok(cmd.clone());
        }

        // Try to find a suitable C compiler to use as linker driver
        // Priority: gcc > clang > cc
        let mut candidates = vec!["gcc", "clang", "cc"];

        // Phase 9: On Windows, also check common MinGW/MSYS2 install locations
        #[cfg(target_os = "windows")]
        {
            candidates.extend_from_slice(&[
                "/c/msys64/mingw64/bin/gcc.exe",
                "C:\\msys64\\mingw64\\bin\\gcc.exe",
                "/c/msys64/usr/bin/gcc.exe",
                "C:\\msys64\\usr\\bin\\gcc.exe",
            ]);
        }

        for candidate in &candidates {
            if Self::command_exists(candidate) {
                return Ok(candidate.to_string());
            }
        }

        // On Windows, also try to find MSVC link.exe (but only the real one)
        #[cfg(target_os = "windows")]
        {
            // Check if link.exe is the MSVC linker (not GNU coreutils link)
            if let Ok(output) = std::process::Command::new("link.exe").arg("/?").output() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                let stderr = String::from_utf8_lossy(&output.stderr);

                // MSVC link.exe will respond to /? with help text containing "Microsoft"
                if stdout.contains("Microsoft") || stderr.contains("Microsoft") {
                    return Ok("link.exe".to_string());
                }
            }
        }

        Err(anyhow::anyhow!(
            "No suitable linker found. Please install gcc or clang.\n\
             On Windows: Install MinGW-w64 (provides gcc) or MSVC Build Tools.\n\
             On Linux/macOS: Install gcc or clang via your package manager."
        ))
    }

    /// Check if a command exists in PATH
    fn command_exists(cmd: &str) -> bool {
        std::process::Command::new(cmd)
            .arg("--version")
            .output()
            .is_ok()
    }

    /// Get the path to loom_runtime static library
    pub fn get_runtime_lib_path(&self) -> Result<PathBuf> {
        if let Some(path) = &self.runtime_lib_path {
            return Ok(path.clone());
        }

        // Auto-detect: search in cargo target directories
        let target_dir = PathBuf::from("target");

        // On Windows, prefer MSVC version (loom_runtime.lib) for MSVC link.exe
        // Fall back to GNU version (libloom_runtime.a) for MinGW/GCC
        #[cfg(target_os = "windows")]
        let candidates = vec![
            // MSVC version (preferred - matches most test usage)
            target_dir.join("release").join("loom_runtime.lib"),
            target_dir.join("debug").join("loom_runtime.lib"),
            // GNU version (MinGW fallback)
            target_dir
                .join("x86_64-pc-windows-gnu")
                .join("release")
                .join("libloom_runtime.a"),
            target_dir
                .join("x86_64-pc-windows-gnu")
                .join("debug")
                .join("libloom_runtime.a"),
        ];

        #[cfg(not(target_os = "windows"))]
        let candidates = vec![
            target_dir.join("release").join("libloom_runtime.a"),
            target_dir.join("debug").join("libloom_runtime.a"),
        ];

        for path in &candidates {
            if path.exists() {
                return Ok(path.clone());
            }
        }

        Err(anyhow::anyhow!(
            "Could not find loom_runtime library. Tried: {:?}",
            candidates
        ))
    }
}

/// Backend trait for code generation
/// Different backends can target Rust, LLVM IR, JavaScript, etc.
pub trait Backend {
    /// Target language/platform name
    fn name(&self) -> &str;

    /// Generate code from a complete PCG
    fn generate(&mut self, pcg: &LirModule) -> Result<String>;

    /// Optional: Generate to a file
    fn generate_to_file(&mut self, pcg: &LirModule, path: &str) -> Result<()> {
        let code = self.generate(pcg)?;
        std::fs::write(path, code)?;
        Ok(())
    }
}

/// Link an object file with loom_runtime to produce an executable
///
/// # Arguments
/// * `object_bytes` - The compiled object file bytes
/// * `output_path` - Path for the final executable (e.g., "target/aot_tests/program.exe")
/// * `config` - Codegen configuration with linker settings
///
/// # Returns
/// Path to the linked executable
pub fn link_executable(
    object_bytes: &[u8],
    output_path: &PathBuf,
    config: &CodegenConfig,
) -> Result<PathBuf> {
    use std::io::Write;
    use std::process::Command;

    // Create output directory if needed
    if let Some(parent) = output_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    // Write object file to temporary location
    let obj_path = output_path.with_extension("o");
    let mut obj_file = std::fs::File::create(&obj_path)?;
    obj_file.write_all(object_bytes)?;
    drop(obj_file);

    // Get runtime library path
    let runtime_lib = config.get_runtime_lib_path()?;

    // Get linker command (may fail if no linker found)
    let linker = config.get_linker_command()?;

    // Build linker command using gcc/clang as linker driver
    // This works across all platforms because gcc knows how to invoke
    // the platform-specific linker with the right arguments
    let mut cmd = Command::new(&linker);

    // Determine if we're using MSVC link.exe or gcc-style linker
    let is_msvc_link =
        linker.to_lowercase().contains("link.exe") || linker.to_lowercase() == "link";

    if is_msvc_link {
        // MSVC link.exe syntax
        cmd.arg(&obj_path)
            .arg(&runtime_lib)
            .arg(format!("/OUT:{}", output_path.display()))
            .arg("/SUBSYSTEM:CONSOLE");

        // Set stack size if specified (for deep recursion)
        if let Some(stack_size) = config.stack_size_bytes {
            cmd.arg(format!("/STACK:{}", stack_size));
        }
    } else {
        // GCC/Clang linker driver syntax (works on all platforms)
        cmd.arg(&obj_path)
            .arg(&runtime_lib)
            .arg("-o")
            .arg(output_path);

        // Set stack size if specified (for deep recursion)
        if let Some(stack_size) = config.stack_size_bytes {
            #[cfg(target_os = "windows")]
            cmd.arg(format!("-Wl,--stack,{}", stack_size));

            #[cfg(not(target_os = "windows"))]
            cmd.arg(format!("-Wl,-z,stack-size={}", stack_size));
        }

        // On Windows with MinGW, need to link against system libraries
        #[cfg(target_os = "windows")]
        {
            cmd.arg("-lkernel32");
            cmd.arg("-lmsvcrt");
            cmd.arg("-lws2_32"); // Phase 9: Windows Sockets 2 (networking)
            cmd.arg("-lstdc++"); // Phase 9: C++ standard library
            cmd.arg("-lgcc"); // Phase 9: GCC runtime (__chkstk)
            cmd.arg("-lgcc_eh"); // Phase 9: GCC exception handling
            cmd.arg("-lbcrypt"); // Phase 9: Windows crypto (used by Rust std)
            cmd.arg("-luserenv"); // Phase 9: User environment (used by Rust std)
            cmd.arg("-lntdll"); // Phase 9: NT kernel functions (NtReadFile, etc.)
            cmd.arg("-ladvapi32"); // Phase 9: Advanced Windows services
            cmd.arg("-lole32"); // Phase 9: OLE services
            cmd.arg("-static-libgcc"); // Phase 9: Stat GCC runtime
            cmd.arg("-static-libstdc++"); // Phase 9: Static C++ runtime
        }
    }

    // Add custom linker args
    for arg in &config.linker_args {
        cmd.arg(arg);
    }

    // Execute linker
    let output = cmd.output()?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        return Err(anyhow::anyhow!(
            "Linker failed: {}\nCommand: {:?}\nStdout: {}\nStderr: {}",
            output.status,
            cmd,
            stdout,
            stderr
        ));
    }

    Ok(output_path.clone())
}

/// Code generation errors
#[derive(Debug, thiserror::Error)]
pub enum CodegenError {
    #[error("Unsupported node type: {0}")]
    UnsupportedNode(String),

    #[error("Missing binding for: {0}")]
    MissingBinding(String),

    #[error("Missing function: {0}")]
    MissingFunction(String),

    #[error("Invalid PCG structure: {0}")]
    InvalidStructure(String),

    #[error("Type error: {0}")]
    TypeError(String),

    #[error("Topological sort failed: cycle detected")]
    CyclicGraph,
}

// loom_runtime/src/stdlib/collections.rs
// Core carrier implementations: Option, Result, Either, List, Pair, Triple
//
// P0 Critical - Week 11 Days 6-7

// ============================================================================
// Option<A>
// ============================================================================

#[repr(C)]
pub enum LoomOption<A> {
    None,
    Some(A),
}

// Note: Generic free functions can't use #[unsafe(no_mangle)]
// We provide concrete instantiations for common types

pub unsafe fn option_free<A>(opt: *mut LoomOption<A>) {
    if !opt.is_null() {
        let _ = Box::from_raw(opt);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn option_free_i64(opt: *mut LoomOption<i64>) {
    unsafe { option_free(opt) }
}

// ============================================================================
// Result<T, E>
// ============================================================================

#[repr(C)]
pub enum LoomResult<T, E> {
    Ok(T),
    Err(E),
}

pub unsafe fn result_free<T, E>(res: *mut LoomResult<T, E>) {
    if !res.is_null() {
        let _ = Box::from_raw(res);
    }
}

// ============================================================================
// Either<A, B>
// ============================================================================

#[repr(C)]
pub enum LoomEither<A, B> {
    Left(A),
    Right(B),
}

pub unsafe fn either_free<A, B>(e: *mut LoomEither<A, B>) {
    if !e.is_null() {
        let _ = Box::from_raw(e);
    }
}

// ============================================================================
// List<A>
// ============================================================================

#[repr(C)]
pub enum LoomList<A> {
    Nil,
    Cons { head: A, tail: Box<LoomList<A>> },
}

impl<A> LoomList<A> {
    pub fn nil() -> Self {
        LoomList::Nil
    }

    pub fn cons(head: A, tail: LoomList<A>) -> Self {
        LoomList::Cons {
            head,
            tail: Box::new(tail),
        }
    }
}

pub unsafe fn list_free<A>(lst: *mut LoomList<A>) {
    if !lst.is_null() {
        let _ = Box::from_raw(lst);
    }
}

// ============================================================================
// Pair<A, B>
// ============================================================================

#[repr(C)]
pub struct LoomPair<A, B> {
    pub fst: A,
    pub snd: B,
}

pub unsafe fn pair_fst<A: Copy, B>(p: *const LoomPair<A, B>) -> A {
    (*p).fst
}

pub unsafe fn pair_snd<A, B: Copy>(p: *const LoomPair<A, B>) -> B {
    (*p).snd
}

pub unsafe fn pair_swap<A, B>(p: *const LoomPair<A, B>) -> *mut LoomPair<B, A>
where
    A: Copy,
    B: Copy,
{
    Box::into_raw(Box::new(LoomPair {
        fst: (*p).snd,
        snd: (*p).fst,
    }))
}

pub unsafe fn pair_free<A, B>(p: *mut LoomPair<A, B>) {
    if !p.is_null() {
        let _ = Box::from_raw(p);
    }
}

// ============================================================================
// Triple<A, B, C>
// ============================================================================

#[repr(C)]
pub struct LoomTriple<A, B, C> {
    pub fst: A,
    pub snd: B,
    pub thd: C,
}

pub unsafe fn triple_fst<A: Copy, B, C>(t: *const LoomTriple<A, B, C>) -> A {
    (*t).fst
}

pub unsafe fn triple_snd<A, B: Copy, C>(t: *const LoomTriple<A, B, C>) -> B {
    (*t).snd
}

pub unsafe fn triple_thd<A, B, C: Copy>(t: *const LoomTriple<A, B, C>) -> C {
    (*t).thd
}

pub unsafe fn triple_free<A, B, C>(t: *mut LoomTriple<A, B, C>) {
    if !t.is_null() {
        let _ = Box::from_raw(t);
    }
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_option() {
        let some = Box::into_raw(Box::new(LoomOption::Some(42i64)));
        match unsafe { &*some } {
            LoomOption::Some(n) => assert_eq!(*n, 42),
            LoomOption::None => panic!("Expected Some"),
        }
        unsafe { option_free(some) };

        let none = Box::into_raw(Box::new(LoomOption::<i64>::None));
        match unsafe { &*none } {
            LoomOption::None => (),
            LoomOption::Some(_) => panic!("Expected None"),
        }
        unsafe { option_free(none) };
    }

    #[test]
    fn test_result() {
        let ok = Box::into_raw(Box::new(LoomResult::<i64, ()>::Ok(100)));
        match unsafe { &*ok } {
            LoomResult::Ok(n) => assert_eq!(*n, 100),
            LoomResult::Err(_) => panic!("Expected Ok"),
        }
        unsafe { result_free(ok) };

        let err = Box::into_raw(Box::new(LoomResult::<(), i64>::Err(404)));
        match unsafe { &*err } {
            LoomResult::Err(e) => assert_eq!(*e, 404),
            LoomResult::Ok(_) => panic!("Expected Err"),
        }
        unsafe { result_free(err) };
    }

    #[test]
    fn test_list() {
        let lst = LoomList::cons(1, LoomList::cons(2, LoomList::cons(3, LoomList::nil())));
        match &lst {
            LoomList::Cons { head, tail } => {
                assert_eq!(*head, 1);
                match &**tail {
                    LoomList::Cons { head, .. } => assert_eq!(*head, 2),
                    _ => panic!(),
                }
            }
            LoomList::Nil => panic!("Expected Cons"),
        }

        let lst_ptr = Box::into_raw(Box::new(lst));
        unsafe { list_free(lst_ptr) };
    }

    #[test]
    fn test_pair() {
        let p = LoomPair {
            fst: 10i64,
            snd: 20i64,
        };
        unsafe {
            assert_eq!(pair_fst(&p), 10);
            assert_eq!(pair_snd(&p), 20);

            let swapped_ptr = pair_swap(&p);
            let swapped = &*swapped_ptr;
            assert_eq!(swapped.fst, 20);
            assert_eq!(swapped.snd, 10);
            pair_free(swapped_ptr);
        }
    }

    #[test]
    fn test_triple() {
        let t = LoomTriple {
            fst: 1i64,
            snd: 2i64,
            thd: 3i64,
        };
        unsafe {
            assert_eq!(triple_fst(&t), 1);
            assert_eq!(triple_snd(&t), 2);
            assert_eq!(triple_thd(&t), 3);
        }
    }

    // ============================================================================
    // Phase 10: Pragmatic Vec-based stdlib for Euler showcase
    // ============================================================================

    extern "C" fn square(x: i64) -> i64 {
        x * x
    }

    #[test]
    fn test_range() {
        let range_ptr = super::loom_range(1, 10);
        unsafe {
            let range = &*range_ptr;
            assert_eq!(range.len(), 10);
            assert_eq!(range[0], 1);
            assert_eq!(range[9], 10);
        }
        super::loom_free_list(range_ptr);
    }

    #[test]
    fn test_map() {
        let range_ptr = super::loom_range(1, 5);
        let mapped_ptr = super::loom_map(square, range_ptr);

        unsafe {
            let mapped = &*mapped_ptr;
            assert_eq!(mapped.len(), 5);
            assert_eq!(mapped[0], 1); // 1²
            assert_eq!(mapped[1], 4); // 2²
            assert_eq!(mapped[2], 9); // 3²
            assert_eq!(mapped[3], 16); // 4²
            assert_eq!(mapped[4], 25); // 5²
        }

        super::loom_free_list(range_ptr);
        super::loom_free_list(mapped_ptr);
    }

    #[test]
    fn test_sum() {
        let range_ptr = super::loom_range(1, 10);
        let sum = super::loom_sum(range_ptr);
        assert_eq!(sum, 55); // 1+2+...+10 = 55
        super::loom_free_list(range_ptr);
    }

    #[test]
    fn test_sum_of_squares() {
        let range_ptr = super::loom_range(1, 10);
        let squares_ptr = super::loom_map(square, range_ptr);
        let sum = super::loom_sum(squares_ptr);

        // 1² + 2² + ... + 10² = 385
        assert_eq!(sum, 385);

        super::loom_free_list(range_ptr);
        super::loom_free_list(squares_ptr);
    }
}

// ============================================================================
// Phase 10: Pragmatic Vec-based stdlib functions
// ============================================================================
// Uses Vec<i64> for quick E2E validation
// Proper LoomList ADT integration deferred to Phase 11

use std::ptr;

/// Generate a list of integers from start to end (inclusive)
/// Returns a heap-allocated Vec<i64>
#[unsafe(no_mangle)]
pub extern "C" fn loom_range(start: i64, end: i64) -> *mut Vec<i64> {
    if start > end {
        // Empty range
        Box::into_raw(Box::new(Vec::new()))
    } else {
        let vec: Vec<i64> = (start..=end).collect();
        Box::into_raw(Box::new(vec))
    }
}

/// Map a function over a list
/// fn_ptr: Closure pointer (i64 -> i64) generated by Cranelift
/// list_ptr: Pointer to Vec<i64>
/// Returns: New Vec<i64> with function applied to each element
#[unsafe(no_mangle)]
pub extern "C" fn loom_map(
    fn_ptr: extern "C" fn(i64) -> i64,
    list_ptr: *mut Vec<i64>,
) -> *mut Vec<i64> {
    if list_ptr.is_null() {
        return ptr::null_mut();
    }

    unsafe {
        let list = &*list_ptr;
        let mapped: Vec<i64> = list.iter().map(|&x| fn_ptr(x)).collect();
        Box::into_raw(Box::new(mapped))
    }
}

/// Sum all elements in a list
/// list_ptr: Pointer to Vec<i64>
/// Returns: Sum of all elements
#[unsafe(no_mangle)]
pub extern "C" fn loom_sum(list_ptr: *mut Vec<i64>) -> i64 {
    if list_ptr.is_null() {
        return 0;
    }

    unsafe {
        let list = &*list_ptr;
        list.iter().sum()
    }
}

/// Free a Vec<i64> allocated by range or map
#[unsafe(no_mangle)]
pub extern "C" fn loom_free_list(list_ptr: *mut Vec<i64>) {
    if !list_ptr.is_null() {
        unsafe {
            let _ = Box::from_raw(list_ptr);
        }
    }
}
