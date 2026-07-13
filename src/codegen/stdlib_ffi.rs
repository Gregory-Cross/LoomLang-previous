// src/codegen/stdlib_ffi.rs
// Standard Library FFI Declarations
//
// This module declares all stdlib FFI functions for Cranelift codegen.
// Functions are imported from loom_runtime with extern "C" linkage.

use cranelift::prelude::*;
use cranelift_module::{Linkage, Module, FuncId};
use std::collections::HashMap;
use anyhow::Result;

/// Registry of all stdlib FFI function declarations
pub struct StdlibFFI {
    /// Maps FFI function names to their FuncIds
    pub ffi_funcs: HashMap<String, FuncId>,
}

impl StdlibFFI {
    /// Create new StdlibFFI registry and declare all functions
    pub fn new<M: Module>(module: &mut M) -> Result<Self> {
        let mut ffi_funcs = HashMap::new();

        // Declare all P0 (critical) FFI functions
        Self::declare_primitives(module, &mut ffi_funcs)?;
        Self::declare_comparisons(module, &mut ffi_funcs)?;
        Self::declare_conversions(module, &mut ffi_funcs)?;
        Self::declare_numeric(module, &mut ffi_funcs)?;
        Self::declare_io(module, &mut ffi_funcs)?;
        Self::declare_allocator(module, &mut ffi_funcs)?;  // Week 15A: Arena allocator
        Self::declare_tuples(module, &mut ffi_funcs)?;     // Week 15B: Tuple primitives
        Self::declare_collections(module, &mut ffi_funcs)?; // Phase 10: Vec-based collections
        Self::declare_arrays(module, &mut ffi_funcs)?;      // Phase 14A/B: Binary decomposition arrays
        Self::declare_tsp_solver(module, &mut ffi_funcs)?;  // Phase 14 Week 5: TSP solver for MAE
        Self::declare_map(module, &mut ffi_funcs)?;         // Phase 16: HashMap<String, i64> for symbol tables
        Self::declare_file_io(module, &mut ffi_funcs)?;     // Phase 16: File I/O for reading source files
        Self::declare_string_ops(module, &mut ffi_funcs)?;  // Phase 16: String operations for lexing
        Self::declare_runtime(module, &mut ffi_funcs)?;     // Phase 16.5: Runtime safety (panic, print, exit)

        Ok(Self { ffi_funcs })
    }

    /// Declare primitive operations (Int, Bool, String)
    fn declare_primitives<M: Module>(
        module: &mut M,
        ffi_funcs: &mut HashMap<String, FuncId>,
    ) -> Result<()> {
        // Int operations
        Self::declare_binary_i64(module, ffi_funcs, "builtin_int_add")?;
        Self::declare_binary_i64(module, ffi_funcs, "builtin_int_sub")?;
        Self::declare_binary_i64(module, ffi_funcs, "builtin_int_mul")?;
        Self::declare_binary_i64(module, ffi_funcs, "builtin_int_div")?;

        // Bool operations
        Self::declare_bool_binary(module, ffi_funcs, "builtin_bool_and")?;
        Self::declare_bool_binary(module, ffi_funcs, "builtin_bool_or")?;
        Self::declare_bool_unary(module, ffi_funcs, "builtin_bool_not")?;

        // String operations
        // string_from_literal(*const i8, i64) -> *mut LoomString
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // Pointer to string data
        sig.params.push(AbiParam::new(types::I64)); // Length
        sig.returns.push(AbiParam::new(types::I64)); // Pointer
        let func_id = module.declare_function("string_from_literal", Linkage::Import, &sig)?;
        ffi_funcs.insert("string_from_literal".to_string(), func_id);

        // string_empty() -> *mut LoomString
        let mut sig = module.make_signature();
        sig.returns.push(AbiParam::new(types::I64)); // Pointer
        let func_id = module.declare_function("string_empty", Linkage::Import, &sig)?;
        ffi_funcs.insert("string_empty".to_string(), func_id);

        // string_length(*const LoomString) -> i64
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // Pointer
        sig.returns.push(AbiParam::new(types::I64));
        let func_id = module.declare_function("string_length", Linkage::Import, &sig)?;
        ffi_funcs.insert("string_length".to_string(), func_id);

        // string_concat(*const LoomString, *const LoomString) -> *mut LoomString
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // Pointer
        sig.params.push(AbiParam::new(types::I64)); // Pointer
        sig.returns.push(AbiParam::new(types::I64)); // Pointer
        let func_id = module.declare_function("string_concat", Linkage::Import, &sig)?;
        ffi_funcs.insert("string_concat".to_string(), func_id);

        // string_free(*mut LoomString)
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // Pointer
        let func_id = module.declare_function("string_free", Linkage::Import, &sig)?;
        ffi_funcs.insert("string_free".to_string(), func_id);

        Ok(())
    }

    /// Declare comparison operations (Eq, Ord)
    fn declare_comparisons<M: Module>(
        module: &mut M,
        ffi_funcs: &mut HashMap<String, FuncId>,
    ) -> Result<()> {
        // Eq: Int
        Self::declare_cmp_i64(module, ffi_funcs, "builtin_int_eq")?;
        Self::declare_cmp_i64(module, ffi_funcs, "builtin_int_neq")?;

        // Eq: Bool
        Self::declare_bool_cmp(module, ffi_funcs, "builtin_bool_eq")?;
        Self::declare_bool_cmp(module, ffi_funcs, "builtin_bool_neq")?;

        // Ord: Int
        // builtin_int_compare(i64, i64) -> Ordering (i8)
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64));
        sig.params.push(AbiParam::new(types::I64));
        sig.returns.push(AbiParam::new(types::I8)); // Ordering enum
        let func_id = module.declare_function("builtin_int_compare", Linkage::Import, &sig)?;
        ffi_funcs.insert("builtin_int_compare".to_string(), func_id);

        Self::declare_binary_i64(module, ffi_funcs, "builtin_int_min")?;
        Self::declare_binary_i64(module, ffi_funcs, "builtin_int_max")?;

        // builtin_int_clamp(i64, i64, i64) -> i64
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64));
        sig.params.push(AbiParam::new(types::I64));
        sig.params.push(AbiParam::new(types::I64));
        sig.returns.push(AbiParam::new(types::I64));
        let func_id = module.declare_function("builtin_int_clamp", Linkage::Import, &sig)?;
        ffi_funcs.insert("builtin_int_clamp".to_string(), func_id);

        Ok(())
    }

    /// Declare conversion operations (Show, Parse)
    fn declare_conversions<M: Module>(
        module: &mut M,
        ffi_funcs: &mut HashMap<String, FuncId>,
    ) -> Result<()> {
        // Show: Int
        // builtin_int_show(i64) -> *mut LoomString
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64));
        sig.returns.push(AbiParam::new(types::I64)); // Pointer
        let func_id = module.declare_function("builtin_int_show", Linkage::Import, &sig)?;
        ffi_funcs.insert("builtin_int_show".to_string(), func_id);

        // Show: Bool
        // builtin_bool_show(bool) -> *mut LoomString
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I8)); // bool as i8
        sig.returns.push(AbiParam::new(types::I64)); // Pointer
        let func_id = module.declare_function("builtin_bool_show", Linkage::Import, &sig)?;
        ffi_funcs.insert("builtin_bool_show".to_string(), func_id);

        // Parse: Int
        // builtin_int_parse(*const LoomString) -> *mut LoomOption<i64>
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // Pointer
        sig.returns.push(AbiParam::new(types::I64)); // Pointer
        let func_id = module.declare_function("builtin_int_parse", Linkage::Import, &sig)?;
        ffi_funcs.insert("builtin_int_parse".to_string(), func_id);

        Ok(())
    }

    /// Declare numeric operations (Signed, EuclideanDomain)
    fn declare_numeric<M: Module>(
        module: &mut M,
        ffi_funcs: &mut HashMap<String, FuncId>,
    ) -> Result<()> {
        // Signed: Int
        Self::declare_unary_i64(module, ffi_funcs, "builtin_int_negate")?;
        Self::declare_unary_i64(module, ffi_funcs, "builtin_int_abs")?;
        Self::declare_unary_i64(module, ffi_funcs, "builtin_int_signum")?;

        // EuclideanDomain: Int
        Self::declare_binary_i64(module, ffi_funcs, "builtin_int_gcd")?;
        Self::declare_binary_i64(module, ffi_funcs, "builtin_int_lcm")?;
        Self::declare_binary_i64(module, ffi_funcs, "builtin_int_quot")?;
        Self::declare_binary_i64(module, ffi_funcs, "builtin_int_rem")?;

        Ok(())
    }

    /// Declare IO operations
    fn declare_io<M: Module>(
        module: &mut M,
        ffi_funcs: &mut HashMap<String, FuncId>,
    ) -> Result<()> {
        // io_print(*const LoomString) -> *mut LoomIO<()>
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // Pointer
        sig.returns.push(AbiParam::new(types::I64)); // Pointer
        let func_id = module.declare_function("io_print", Linkage::Import, &sig)?;
        ffi_funcs.insert("io_print".to_string(), func_id);

        // io_read_line() -> *mut LoomIO<*mut LoomString>
        let mut sig = module.make_signature();
        sig.returns.push(AbiParam::new(types::I64)); // Pointer
        let func_id = module.declare_function("io_read_line", Linkage::Import, &sig)?;
        ffi_funcs.insert("io_read_line".to_string(), func_id);

        // io_run_unit(*mut LoomIO<()>)
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // Pointer
        let func_id = module.declare_function("io_run_unit", Linkage::Import, &sig)?;
        ffi_funcs.insert("io_run_unit".to_string(), func_id);

        // io_run_string(*mut LoomIO<*mut LoomString>) -> *mut LoomString
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // Pointer
        sig.returns.push(AbiParam::new(types::I64)); // Pointer
        let func_id = module.declare_function("io_run_string", Linkage::Import, &sig)?;
        ffi_funcs.insert("io_run_string".to_string(), func_id);

        Ok(())
    }

    /// Week 15A: Declare arena allocator functions
    fn declare_allocator<M: Module>(
        module: &mut M,
        ffi_funcs: &mut HashMap<String, FuncId>,
    ) -> Result<()> {
        // arena_init(size: i64) -> bool
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // size
        sig.returns.push(AbiParam::new(types::I8)); // bool (success)
        let func_id = module.declare_function("arena_init", Linkage::Import, &sig)?;
        ffi_funcs.insert("arena_init".to_string(), func_id);

        // arena_malloc(size: i64) -> i64 (pointer)
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // size
        sig.returns.push(AbiParam::new(types::I64)); // pointer
        let func_id = module.declare_function("arena_malloc", Linkage::Import, &sig)?;
        ffi_funcs.insert("arena_malloc".to_string(), func_id);

        // arena_free(ptr: i64) -> void (no-op)
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // pointer
        let func_id = module.declare_function("arena_free", Linkage::Import, &sig)?;
        ffi_funcs.insert("arena_free".to_string(), func_id);

        // arena_reset() -> void
        let sig = module.make_signature();
        let func_id = module.declare_function("arena_reset", Linkage::Import, &sig)?;
        ffi_funcs.insert("arena_reset".to_string(), func_id);

        Ok(())
    }

    /// Week 15B: Declare tuple primitive functions
    fn declare_tuples<M: Module>(
        module: &mut M,
        ffi_funcs: &mut HashMap<String, FuncId>,
    ) -> Result<()> {
        // tuple_new(tag: i64, field_count: i64) -> i64 (pointer)
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // tag
        sig.params.push(AbiParam::new(types::I64)); // field_count
        sig.returns.push(AbiParam::new(types::I64)); // pointer
        let func_id = module.declare_function("tuple_new", Linkage::Import, &sig)?;
        ffi_funcs.insert("tuple_new".to_string(), func_id);

        // tuple_set(tuple_ptr: i64, index: i64, value: i64) -> i64 (success)
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // tuple_ptr
        sig.params.push(AbiParam::new(types::I64)); // index
        sig.params.push(AbiParam::new(types::I64)); // value
        sig.returns.push(AbiParam::new(types::I64)); // success (1 or 0)
        let func_id = module.declare_function("tuple_set", Linkage::Import, &sig)?;
        ffi_funcs.insert("tuple_set".to_string(), func_id);

        // tuple_get(tuple_ptr: i64, index: i64) -> i64 (value)
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // tuple_ptr
        sig.params.push(AbiParam::new(types::I64)); // index
        sig.returns.push(AbiParam::new(types::I64)); // value
        let func_id = module.declare_function("tuple_get", Linkage::Import, &sig)?;
        ffi_funcs.insert("tuple_get".to_string(), func_id);

        // tuple_get_tag(tuple_ptr: i64) -> i64 (tag)
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // tuple_ptr
        sig.returns.push(AbiParam::new(types::I64)); // tag
        let func_id = module.declare_function("tuple_get_tag", Linkage::Import, &sig)?;
        ffi_funcs.insert("tuple_get_tag".to_string(), func_id);

        // tuple_get_field_count(tuple_ptr: i64) -> i64 (field_count)
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // tuple_ptr
        sig.returns.push(AbiParam::new(types::I64)); // field_count
        let func_id = module.declare_function("tuple_get_field_count", Linkage::Import, &sig)?;
        ffi_funcs.insert("tuple_get_field_count".to_string(), func_id);

        // tuple_free(tuple_ptr: i64) -> void (no-op)
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // tuple_ptr
        let func_id = module.declare_function("tuple_free", Linkage::Import, &sig)?;
        ffi_funcs.insert("tuple_free".to_string(), func_id);

        Ok(())
    }

    // ========================================================================
    // Helper functions for common signatures
    // ========================================================================

    /// Declare unary i64 function: (i64) -> i64
    fn declare_unary_i64<M: Module>(
        module: &mut M,
        ffi_funcs: &mut HashMap<String, FuncId>,
        name: &str,
    ) -> Result<()> {
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64));
        sig.returns.push(AbiParam::new(types::I64));
        let func_id = module.declare_function(name, Linkage::Import, &sig)?;
        ffi_funcs.insert(name.to_string(), func_id);
        Ok(())
    }

    /// Declare binary i64 function: (i64, i64) -> i64
    fn declare_binary_i64<M: Module>(
        module: &mut M,
        ffi_funcs: &mut HashMap<String, FuncId>,
        name: &str,
    ) -> Result<()> {
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64));
        sig.params.push(AbiParam::new(types::I64));
        sig.returns.push(AbiParam::new(types::I64));
        let func_id = module.declare_function(name, Linkage::Import, &sig)?;
        ffi_funcs.insert(name.to_string(), func_id);
        Ok(())
    }

    /// Declare comparison i64 function: (i64, i64) -> bool
    fn declare_cmp_i64<M: Module>(
        module: &mut M,
        ffi_funcs: &mut HashMap<String, FuncId>,
        name: &str,
    ) -> Result<()> {
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64));
        sig.params.push(AbiParam::new(types::I64));
        sig.returns.push(AbiParam::new(types::I8)); // bool as i8
        let func_id = module.declare_function(name, Linkage::Import, &sig)?;
        ffi_funcs.insert(name.to_string(), func_id);
        Ok(())
    }

    /// Declare binary bool function: (bool, bool) -> bool
    fn declare_bool_binary<M: Module>(
        module: &mut M,
        ffi_funcs: &mut HashMap<String, FuncId>,
        name: &str,
    ) -> Result<()> {
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I8)); // bool as i8
        sig.params.push(AbiParam::new(types::I8)); // bool as i8
        sig.returns.push(AbiParam::new(types::I8)); // bool as i8
        let func_id = module.declare_function(name, Linkage::Import, &sig)?;
        ffi_funcs.insert(name.to_string(), func_id);
        Ok(())
    }

    /// Declare unary bool function: (bool) -> bool
    fn declare_bool_unary<M: Module>(
        module: &mut M,
        ffi_funcs: &mut HashMap<String, FuncId>,
        name: &str,
    ) -> Result<()> {
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I8)); // bool as i8
        sig.returns.push(AbiParam::new(types::I8)); // bool as i8
        let func_id = module.declare_function(name, Linkage::Import, &sig)?;
        ffi_funcs.insert(name.to_string(), func_id);
        Ok(())
    }

    /// Declare bool comparison function: (bool, bool) -> bool
    fn declare_bool_cmp<M: Module>(
        module: &mut M,
        ffi_funcs: &mut HashMap<String, FuncId>,
        name: &str,
    ) -> Result<()> {
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I8)); // bool as i8
        sig.params.push(AbiParam::new(types::I8)); // bool as i8
        sig.returns.push(AbiParam::new(types::I8)); // bool as i8
        let func_id = module.declare_function(name, Linkage::Import, &sig)?;
        ffi_funcs.insert(name.to_string(), func_id);
        Ok(())
    }

    /// Get FuncId for an FFI function by name
    pub fn get_func_id(&self, name: &str) -> Option<FuncId> {
        self.ffi_funcs.get(name).copied()
    }

    /// Map a Loom stdlib call (Contract.method) to FFI function name
    /// Returns the FFI function name if this is a recognized stdlib call
    pub fn map_stdlib_call(func_name: &str) -> Option<&'static str> {
        match func_name {
            // Arithmetic primitives
            "Int.add" | "+.Int" => Some("builtin_int_add"),
            "Int.sub" | "-.Int" => Some("builtin_int_sub"),
            "Int.mul" | "*.Int" => Some("builtin_int_mul"),
            "Int.div" | "/.Int" => Some("builtin_int_div"),

            // Bool operations
            "Bool.and" => Some("builtin_bool_and"),
            "Bool.or" => Some("builtin_bool_or"),
            "Bool.not" => Some("builtin_bool_not"),

            // String operations
            "String.empty" => Some("string_empty"),
            "String.length" => Some("string_length"),
            "String.concat" => Some("string_concat"),

            // Eq contract - Int
            "Eq.eq.Int" | "Eq[Int].eq" => Some("builtin_int_eq"),
            "Eq.neq.Int" | "Eq[Int].neq" => Some("builtin_int_neq"),

            // Eq contract - Bool
            "Eq.eq.Bool" | "Eq[Bool].eq" => Some("builtin_bool_eq"),
            "Eq.neq.Bool" | "Eq[Bool].neq" => Some("builtin_bool_neq"),

            // Ord contract - Int
            "Ord.compare.Int" | "Ord[Int].compare" => Some("builtin_int_compare"),
            "Ord.min.Int" | "Ord[Int].min" => Some("builtin_int_min"),
            "Ord.max.Int" | "Ord[Int].max" => Some("builtin_int_max"),
            "Ord.clamp.Int" | "Ord[Int].clamp" => Some("builtin_int_clamp"),

            // Show contract - Int
            "Show.show.Int" | "Show[Int].show" => Some("builtin_int_show"),

            // Show contract - Bool
            "Show.show.Bool" | "Show[Bool].show" => Some("builtin_bool_show"),

            // Parse contract - Int
            "Parse.parse.Int" | "Parse[Int].parse" => Some("builtin_int_parse"),

            // Signed contract - Int
            "Signed.negate.Int" | "Signed[Int].negate" => Some("builtin_int_negate"),
            "Signed.abs.Int" | "Signed[Int].abs" => Some("builtin_int_abs"),
            "Signed.signum.Int" | "Signed[Int].signum" => Some("builtin_int_signum"),

            // EuclideanDomain contract - Int
            "EuclideanDomain.gcd.Int" | "EuclideanDomain[Int].gcd" => Some("builtin_int_gcd"),
            "EuclideanDomain.lcm.Int" | "EuclideanDomain[Int].lcm" => Some("builtin_int_lcm"),
            "EuclideanDomain.quot.Int" | "EuclideanDomain[Int].quot" => Some("builtin_int_quot"),
            "EuclideanDomain.rem.Int" | "EuclideanDomain[Int].rem" => Some("builtin_int_rem"),

            // IO operations
            "IO.print" => Some("io_print"),
            "IO.readLine" => Some("io_read_line"),
            "IO.run" => Some("io_run_unit"),

            // TSP Solver (Phase 14 Week 5: MAE benchmark)
            "stdlib.implementations.tsp_solver.solve_bisection_recursive" => Some("solve_bisection_recursive"),
            "stdlib.implementations.tsp_solver.improve_tour_2opt" => Some("improve_tour_2opt"),

            _ => None,
        }
    }

    /// Get FuncId for a Loom stdlib call
    /// First tries to map the call to an FFI function name, then looks up the FuncId
    pub fn get_stdlib_func_id(&self, func_name: &str) -> Option<FuncId> {
        Self::map_stdlib_call(func_name)
            .and_then(|ffi_name| self.get_func_id(ffi_name))
    }

    /// Get all Loom stdlib call mappings (Contract.method -> FuncId)
    /// This allows codegen to resolve stdlib calls by their Loom names
    pub fn get_all_stdlib_mappings(&self) -> HashMap<String, FuncId> {
        let mut mappings = HashMap::new();

        // All possible Loom stdlib call patterns
        let patterns = vec![
            // Arithmetic primitives
            ("Int.add", "builtin_int_add"),
            ("+.Int", "builtin_int_add"),
            ("Int.sub", "builtin_int_sub"),
            ("-.Int", "builtin_int_sub"),
            ("Int.mul", "builtin_int_mul"),
            ("*.Int", "builtin_int_mul"),
            ("Int.div", "builtin_int_div"),
            ("/.Int", "builtin_int_div"),

            // Bool operations
            ("Bool.and", "builtin_bool_and"),
            ("Bool.or", "builtin_bool_or"),
            ("Bool.not", "builtin_bool_not"),

            // String operations
            ("String.empty", "string_empty"),
            ("String.length", "string_length"),
            ("String.concat", "string_concat"),

            // Eq contract - Int
            ("Eq.eq.Int", "builtin_int_eq"),
            ("Eq[Int].eq", "builtin_int_eq"),
            ("Eq.neq.Int", "builtin_int_neq"),
            ("Eq[Int].neq", "builtin_int_neq"),

            // Eq contract - Bool
            ("Eq.eq.Bool", "builtin_bool_eq"),
            ("Eq[Bool].eq", "builtin_bool_eq"),
            ("Eq.neq.Bool", "builtin_bool_neq"),
            ("Eq[Bool].neq", "builtin_bool_neq"),

            // Ord contract - Int
            ("Ord.compare.Int", "builtin_int_compare"),
            ("Ord[Int].compare", "builtin_int_compare"),
            ("Ord.min.Int", "builtin_int_min"),
            ("Ord[Int].min", "builtin_int_min"),
            ("Ord.max.Int", "builtin_int_max"),
            ("Ord[Int].max", "builtin_int_max"),
            ("Ord.clamp.Int", "builtin_int_clamp"),
            ("Ord[Int].clamp", "builtin_int_clamp"),

            // Show contract - Int
            ("Show.show.Int", "builtin_int_show"),
            ("Show[Int].show", "builtin_int_show"),

            // Show contract - Bool
            ("Show.show.Bool", "builtin_bool_show"),
            ("Show[Bool].show", "builtin_bool_show"),

            // Parse contract - Int
            ("Parse.parse.Int", "builtin_int_parse"),
            ("Parse[Int].parse", "builtin_int_parse"),

            // Signed contract - Int
            ("Signed.negate.Int", "builtin_int_negate"),
            ("Signed[Int].negate", "builtin_int_negate"),
            ("Signed.abs.Int", "builtin_int_abs"),
            ("Signed[Int].abs", "builtin_int_abs"),
            ("Signed.signum.Int", "builtin_int_signum"),
            ("Signed[Int].signum", "builtin_int_signum"),

            // EuclideanDomain contract - Int
            ("EuclideanDomain.gcd.Int", "builtin_int_gcd"),
            ("EuclideanDomain[Int].gcd", "builtin_int_gcd"),
            ("EuclideanDomain.lcm.Int", "builtin_int_lcm"),
            ("EuclideanDomain[Int].lcm", "builtin_int_lcm"),
            ("EuclideanDomain.quot.Int", "builtin_int_quot"),
            ("EuclideanDomain[Int].quot", "builtin_int_quot"),
            ("EuclideanDomain.rem.Int", "builtin_int_rem"),
            ("EuclideanDomain[Int].rem", "builtin_int_rem"),

            // IO operations
            ("IO.print", "io_print"),
            ("IO.readLine", "io_read_line"),
            ("IO.run", "io_run_unit"),

            // Bitwise operations (Phase 14B)
            ("xor", "loom_xor"),
            ("shr", "loom_shr"),
            ("shl", "loom_shl"),
            ("is_odd", "loom_is_odd"),
            ("is_even", "loom_is_even"),

            // TSP Solver (Phase 14 Week 5: MAE benchmark)
            ("stdlib.implementations.tsp_solver.solve_bisection_recursive", "solve_bisection_recursive"),
        ];

        for (loom_name, ffi_name) in patterns {
            if let Some(func_id) = self.ffi_funcs.get(ffi_name) {
                mappings.insert(loom_name.to_string(), *func_id);
            }
        }

        mappings
    }

    /// Get all raw FFI function mappings (FFI name → FuncId)
    /// Includes internal compiler functions like string_from_literal
    pub fn get_ffi_functions(&self) -> &HashMap<String, FuncId> {
        &self.ffi_funcs
    }

    /// Check if an FFI function allocates heap memory
    /// Returns true if the function returns a pointer to heap-allocated data
    ///
    /// Week 21 Task 1: FFI allocation tracking for LifetimeVerifier
    /// These functions must have Drop nodes inserted for their return values
    pub fn is_allocating_ffi(ffi_name: &str) -> bool {
        matches!(
            ffi_name,
            // String allocations (return *mut LoomString)
            "string_from_literal"
                | "string_empty"
                | "string_concat"
                | "builtin_int_show"
                | "builtin_bool_show"
                | "builtin_rational_show"
                | "ordering_show"
                | "builtin_int_debug"
                | "builtin_bool_debug"
                | "builtin_string_debug"
                // Parse allocations (return *mut LoomOption<T>)
                | "builtin_int_parse"
                | "builtin_bool_parse"
                | "builtin_rational_parse"
                // IO allocations (return *mut LoomIO<T>)
                | "io_print"
                | "io_read_line"
                | "io_run_string"
                | "io_pure_int"
                // Tuple allocations (arena-allocated)
                | "tuple_new"
        )
    }

    /// Declare collection operations (Phase 10: Vec-based implementations)
    fn declare_collections<M: Module>(
        module: &mut M,
        ffi_funcs: &mut HashMap<String, FuncId>,
    ) -> Result<()> {
        // loom_range(start: i64, end: i64) -> *mut Vec<i64>
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // start
        sig.params.push(AbiParam::new(types::I64)); // end
        sig.returns.push(AbiParam::new(types::I64)); // list pointer
        let func_id = module.declare_function("loom_range", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_range".to_string(), func_id);

        // loom_map(fn_ptr: i64, list_ptr: i64) -> *mut Vec<i64>
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // function pointer
        sig.params.push(AbiParam::new(types::I64)); // list pointer
        sig.returns.push(AbiParam::new(types::I64)); // result list pointer
        let func_id = module.declare_function("loom_map", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_map".to_string(), func_id);

        // loom_sum(list_ptr: i64) -> i64
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // list pointer
        sig.returns.push(AbiParam::new(types::I64)); // sum result
        let func_id = module.declare_function("loom_sum", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_sum".to_string(), func_id);

        // loom_free_list(list_ptr: i64)
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // list pointer
        let func_id = module.declare_function("loom_free_list", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_free_list".to_string(), func_id);

        Ok(())
    }

    /// Declare array operations for binary decomposition (Phase 14A/B)
    fn declare_arrays<M: Module>(
        module: &mut M,
        ffi_funcs: &mut HashMap<String, FuncId>,
    ) -> Result<()> {
        // loom_array_new() -> *mut LoomArray
        let mut sig = module.make_signature();
        sig.returns.push(AbiParam::new(types::I64)); // Array pointer
        let func_id = module.declare_function("loom_array_new", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_array_new".to_string(), func_id);

        // loom_array_get(array: *const LoomArray, index: i64) -> i64
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // Array pointer
        sig.params.push(AbiParam::new(types::I64)); // Index
        sig.returns.push(AbiParam::new(types::I64)); // Value
        let func_id = module.declare_function("loom_array_get", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_array_get".to_string(), func_id);

        // loom_array_set(array: *mut LoomArray, index: i64, value: i64) -> *mut LoomArray
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // Array pointer
        sig.params.push(AbiParam::new(types::I64)); // Index
        sig.params.push(AbiParam::new(types::I64)); // Value
        sig.returns.push(AbiParam::new(types::I64)); // Modified array pointer
        let func_id = module.declare_function("loom_array_set", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_array_set".to_string(), func_id);

        // loom_array_len(array: *const LoomArray) -> i64
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // Array pointer
        sig.returns.push(AbiParam::new(types::I64)); // Length
        let func_id = module.declare_function("loom_array_len", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_array_len".to_string(), func_id);

        // loom_array_free(array: *mut LoomArray)
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // Array pointer
        let func_id = module.declare_function("loom_array_free", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_array_free".to_string(), func_id);

        // === Triple helpers for dragon curve (Phase 14B) ===

        // loom_make_triple(a: i64, b: i64, c: i64) -> i64
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // a
        sig.params.push(AbiParam::new(types::I64)); // b
        sig.params.push(AbiParam::new(types::I64)); // c
        sig.returns.push(AbiParam::new(types::I64)); // Encoded triple
        let func_id = module.declare_function("loom_make_triple", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_make_triple".to_string(), func_id);

        // loom_get_triple_0/1/2(triple: i64) -> i64
        for i in 0..3 {
            let name = format!("loom_get_triple_{}", i);
            let mut sig = module.make_signature();
            sig.params.push(AbiParam::new(types::I64)); // Triple
            sig.returns.push(AbiParam::new(types::I64)); // Component
            let func_id = module.declare_function(&name, Linkage::Import, &sig)?;
            ffi_funcs.insert(name, func_id);
        }

        // loom_compose_transforms(t1: i64, t2: i64) -> i64
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // Transform 1
        sig.params.push(AbiParam::new(types::I64)); // Transform 2
        sig.returns.push(AbiParam::new(types::I64)); // Composed transform
        let func_id = module.declare_function("loom_compose_transforms", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_compose_transforms".to_string(), func_id);

        // loom_apply_transform(state: i64, transform: i64) -> i64
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // State
        sig.params.push(AbiParam::new(types::I64)); // Transform
        sig.returns.push(AbiParam::new(types::I64)); // New state
        let func_id = module.declare_function("loom_apply_transform", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_apply_transform".to_string(), func_id);

        // === Bit manipulation for binary decomposition ===

        // loom_is_odd(n: i64) -> bool
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // Number
        sig.returns.push(AbiParam::new(types::I8)); // Boolean (0 or 1)
        let func_id = module.declare_function("loom_is_odd", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_is_odd".to_string(), func_id);

        // loom_is_even(n: i64) -> bool
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // Number
        sig.returns.push(AbiParam::new(types::I8)); // Boolean (0 or 1)
        let func_id = module.declare_function("loom_is_even", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_is_even".to_string(), func_id);

        // loom_xor(a: i64, b: i64) -> i64
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // First operand
        sig.params.push(AbiParam::new(types::I64)); // Second operand
        sig.returns.push(AbiParam::new(types::I64)); // Result
        let func_id = module.declare_function("loom_xor", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_xor".to_string(), func_id);

        // loom_shr(n: i64, bits: i64) -> i64
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // Number
        sig.params.push(AbiParam::new(types::I64)); // Shift amount
        sig.returns.push(AbiParam::new(types::I64)); // Result
        let func_id = module.declare_function("loom_shr", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_shr".to_string(), func_id);

        // loom_shl(n: i64, bits: i64) -> i64
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // Number
        sig.params.push(AbiParam::new(types::I64)); // Shift amount
        sig.returns.push(AbiParam::new(types::I64)); // Result
        let func_id = module.declare_function("loom_shl", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_shl".to_string(), func_id);

        Ok(())
    }

    /// Declare TSP solver operations (Phase 14 Week 5: MAE benchmark)
    fn declare_tsp_solver<M: Module>(
        module: &mut M,
        ffi_funcs: &mut HashMap<String, FuncId>,
    ) -> Result<()> {
        // solve_bisection_recursive(tsp_ptr: i64) -> i64
        // Main entry point for Finsler bisection TSP solver
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // TSPFinsler pointer
        sig.returns.push(AbiParam::new(types::I64)); // List<Int> pointer
        let func_id = module.declare_function("solve_bisection_recursive", Linkage::Import, &sig)?;
        ffi_funcs.insert("solve_bisection_recursive".to_string(), func_id);

        Ok(())
    }

    /// Declare Phase 16 Map operations (HashMap<String, i64> for symbol tables)
    fn declare_map<M: Module>(
        module: &mut M,
        ffi_funcs: &mut HashMap<String, FuncId>,
    ) -> Result<()> {
        // loom_map_str_new() -> *mut HashMap<String, i64>
        let mut sig = module.make_signature();
        sig.returns.push(AbiParam::new(types::I64)); // map pointer
        let func_id = module.declare_function("loom_map_str_new", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_map_str_new".to_string(), func_id);

        // loom_map_str_insert(map: *mut HashMap, key: *const LoomString, value: i64) -> i64
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // map pointer
        sig.params.push(AbiParam::new(types::I64)); // key pointer
        sig.params.push(AbiParam::new(types::I64)); // value
        sig.returns.push(AbiParam::new(types::I64)); // 1 if new, 0 if replaced/error
        let func_id = module.declare_function("loom_map_str_insert", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_map_str_insert".to_string(), func_id);

        // loom_map_str_get(map: *const HashMap, key: *const LoomString) -> i64
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // map pointer
        sig.params.push(AbiParam::new(types::I64)); // key pointer
        sig.returns.push(AbiParam::new(types::I64)); // value or 0
        let func_id = module.declare_function("loom_map_str_get", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_map_str_get".to_string(), func_id);

        // loom_map_str_contains(map: *const HashMap, key: *const LoomString) -> i64
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // map pointer
        sig.params.push(AbiParam::new(types::I64)); // key pointer
        sig.returns.push(AbiParam::new(types::I64)); // 1 if exists, 0 if not
        let func_id = module.declare_function("loom_map_str_contains", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_map_str_contains".to_string(), func_id);

        // loom_map_str_remove(map: *mut HashMap, key: *const LoomString) -> i64
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // map pointer
        sig.params.push(AbiParam::new(types::I64)); // key pointer
        sig.returns.push(AbiParam::new(types::I64)); // old value or 0
        let func_id = module.declare_function("loom_map_str_remove", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_map_str_remove".to_string(), func_id);

        // loom_map_str_size(map: *const HashMap) -> i64
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // map pointer
        sig.returns.push(AbiParam::new(types::I64)); // size
        let func_id = module.declare_function("loom_map_str_size", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_map_str_size".to_string(), func_id);

        // loom_map_str_free(map: *mut HashMap)
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // map pointer
        let func_id = module.declare_function("loom_map_str_free", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_map_str_free".to_string(), func_id);

        Ok(())
    }

    /// Declare Phase 16 File I/O operations (reading source files for self-hosting)
    fn declare_file_io<M: Module>(
        module: &mut M,
        ffi_funcs: &mut HashMap<String, FuncId>,
    ) -> Result<()> {
        // loom_read_file(path: *const LoomString) -> *mut LoomString
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // path pointer
        sig.returns.push(AbiParam::new(types::I64)); // content pointer (or null on error)
        let func_id = module.declare_function("loom_read_file", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_read_file".to_string(), func_id);

        // loom_write_file(path: *const LoomString, content: *const LoomString) -> i64
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // path pointer
        sig.params.push(AbiParam::new(types::I64)); // content pointer
        sig.returns.push(AbiParam::new(types::I64)); // 1 on success, 0 on error
        let func_id = module.declare_function("loom_write_file", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_write_file".to_string(), func_id);

        // loom_file_exists(path: *const LoomString) -> i64
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // path pointer
        sig.returns.push(AbiParam::new(types::I64)); // 1 if exists, 0 if not
        let func_id = module.declare_function("loom_file_exists", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_file_exists".to_string(), func_id);

        // loom_file_size(path: *const LoomString) -> i64
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // path pointer
        sig.returns.push(AbiParam::new(types::I64)); // size in bytes or -1 on error
        let func_id = module.declare_function("loom_file_size", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_file_size".to_string(), func_id);

        Ok(())
    }

    /// Declare Phase 16 String Operations (charAt, substring, equals for lexing)
    fn declare_string_ops<M: Module>(
        module: &mut M,
        ffi_funcs: &mut HashMap<String, FuncId>,
    ) -> Result<()> {
        // string_char_at(s: *const LoomString, index: i64) -> i64
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // string pointer
        sig.params.push(AbiParam::new(types::I64)); // index
        sig.returns.push(AbiParam::new(types::I64)); // character code or -1
        let func_id = module.declare_function("string_char_at", Linkage::Import, &sig)?;
        ffi_funcs.insert("string_char_at".to_string(), func_id);

        // string_substring(s: *const LoomString, start: i64, end: i64) -> *mut LoomString
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // string pointer
        sig.params.push(AbiParam::new(types::I64)); // start index
        sig.params.push(AbiParam::new(types::I64)); // end index
        sig.returns.push(AbiParam::new(types::I64)); // substring pointer or null
        let func_id = module.declare_function("string_substring", Linkage::Import, &sig)?;
        ffi_funcs.insert("string_substring".to_string(), func_id);

        // string_equals(a: *const LoomString, b: *const LoomString) -> i64
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // first string pointer
        sig.params.push(AbiParam::new(types::I64)); // second string pointer
        sig.returns.push(AbiParam::new(types::I64)); // 1 if equal, 0 if not
        let func_id = module.declare_function("string_equals", Linkage::Import, &sig)?;
        ffi_funcs.insert("string_equals".to_string(), func_id);

        Ok(())
    }

    /// Declare Phase 16.5 Runtime Safety (panic, abort, exit, print)
    fn declare_runtime<M: Module>(
        module: &mut M,
        ffi_funcs: &mut HashMap<String, FuncId>,
    ) -> Result<()> {
        // loom_panic(message: *const LoomString) -> !
        // Note: In Cranelift, noreturn functions still need a signature
        // We use an empty return signature
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // message pointer
        let func_id = module.declare_function("loom_panic", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_panic".to_string(), func_id);

        // loom_abort() -> !
        let mut sig = module.make_signature();
        let func_id = module.declare_function("loom_abort", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_abort".to_string(), func_id);

        // loom_exit(code: i64) -> !
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // exit code
        let func_id = module.declare_function("loom_exit", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_exit".to_string(), func_id);

        // loom_print(message: *const LoomString)
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // message pointer
        let func_id = module.declare_function("loom_print", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_print".to_string(), func_id);

        // loom_eprint(message: *const LoomString)
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // message pointer
        let func_id = module.declare_function("loom_eprint", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_eprint".to_string(), func_id);

        // loom_print_int(n: i64)
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // integer to print
        let func_id = module.declare_function("loom_print_int", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_print_int".to_string(), func_id);

        // loom_eprint_int(n: i64)
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // integer to print
        let func_id = module.declare_function("loom_eprint_int", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_eprint_int".to_string(), func_id);


        // int_to_string(n: i64) -> *mut LoomString
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // integer to convert
        sig.returns.push(AbiParam::new(types::I64)); // result string pointer
        let func_id = module.declare_function("int_to_string", Linkage::Import, &sig)?;
        ffi_funcs.insert("int_to_string".to_string(), func_id);

        // string_from_char(ch: i64) -> *mut LoomString
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // character code
        sig.returns.push(AbiParam::new(types::I64)); // result string pointer
        let func_id = module.declare_function("string_from_char", Linkage::Import, &sig)?;
        ffi_funcs.insert("string_from_char".to_string(), func_id);

        // loom_env_argc() -> i64
        let mut sig = module.make_signature();
        sig.returns.push(AbiParam::new(types::I64)); // argument count
        let func_id = module.declare_function("loom_env_argc", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_env_argc".to_string(), func_id);

        // loom_env_arg(index: i64) -> *mut LoomString
        let mut sig = module.make_signature();
        sig.params.push(AbiParam::new(types::I64)); // argument index
        sig.returns.push(AbiParam::new(types::I64)); // argument string pointer or null
        let func_id = module.declare_function("loom_env_arg", Linkage::Import, &sig)?;
        ffi_funcs.insert("loom_env_arg".to_string(), func_id);

        Ok(())
    }

    /// Check if a Loom stdlib call allocates (via Contract.method syntax)
    /// Returns true if this call maps to an allocating FFI function
    pub fn is_allocating_stdlib_call(func_name: &str) -> bool {
        if let Some(ffi_name) = Self::map_stdlib_call(func_name) {
            Self::is_allocating_ffi(ffi_name)
        } else {
            false
        }
    }
}
