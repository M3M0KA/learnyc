//! # Stage 4: LLVM Optimization & Native Compilation
//!
//! Once `codegen.rs` has produced unoptimized textual LLVM IR (`.ll`), we hand
//! it off to two standard LLVM command-line tools:
//!
//! 1. **`opt`** — LLVM's optimizer.
//!    It reads `.ll` IR, runs a pipeline of optimization passes (like `mem2reg`,
//!    constant folding, function inlining, and dead-code elimination), and
//!    writes back simplified, faster `.ll` IR.
//!
//! 2. **`clang`** — LLVM's compiler driver & linker.
//!    It compiles the `.ll` IR into machine code for your CPU (e.g., x86-64)
//!    and links it against the C standard library (`libc`, which provides
//!    `printf` and the OS startup code).

use std::path::Path;
use std::process::Command;

/// Optimization level passed to LLVM's `opt` pass pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptLevel {
    O0,
    O1,
    O2,
    O3,
}

impl OptLevel {
    /// Returns the LLVM new-pass-manager pipeline name for this level.
    pub fn as_pass_pipeline(self) -> &'static str {
        match self {
            OptLevel::O0 => "default<O0>",
            OptLevel::O1 => "default<O1>",
            OptLevel::O2 => "default<O2>",
            OptLevel::O3 => "default<O3>",
        }
    }
}

/// Finds an LLVM binary such as `opt` or `clang`.
///
/// Linux distributions (like Debian/Ubuntu) often install versioned binaries
/// (`opt-19`, `clang-19`) without an unversioned `opt` or `clang` symlink.
/// Checking versioned names first and falling back to the unversioned name
/// ensures this works cleanly across setups.
pub fn find_llvm_tool(base: &str) -> Result<String, String> {
    let candidates = [
        format!("{base}-19"),
        format!("{base}-18"),
        format!("{base}-17"),
        format!("{base}-16"),
        base.to_string(),
    ];

    for candidate in &candidates {
        if let Ok(output) = Command::new(candidate).arg("--version").output() {
            if output.status.success() {
                return Ok(candidate.clone());
            }
        }
    }

    Err(format!(
        "Could not find '{base}' (tried {}). Please install LLVM / Clang.",
        candidates.join(", ")
    ))
}

/// Runs LLVM's `opt` tool on `ir_path`, writes optimized IR to `opt_ir_path`,
/// and returns the optimized IR text so `--emit-opt-ir` can display it.
pub fn optimize_ir(
    ir_path: &Path,
    opt_ir_path: &Path,
    opt_level: OptLevel,
) -> Result<String, String> {
    let opt_bin = find_llvm_tool("opt")?;
    let passes = opt_level.as_pass_pipeline();

    // `-S` tells `opt` to emit human-readable textual LLVM IR instead of binary bitcode.
    let output = Command::new(&opt_bin)
        .arg("-S")
        .arg(format!("-passes={passes}"))
        .arg(ir_path)
        .arg("-o")
        .arg(opt_ir_path)
        .output()
        .map_err(|e| format!("Failed to execute '{opt_bin}': {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("'{opt_bin}' failed:\n{stderr}"));
    }

    std::fs::read_to_string(opt_ir_path).map_err(|e| {
        format!(
            "Failed to read optimized IR '{}': {e}",
            opt_ir_path.display()
        )
    })
}

/// Compiles textual LLVM IR (`ir_path`) into a native executable at `output_bin`
/// using `clang`.
pub fn compile_ir_to_binary(ir_path: &Path, output_bin: &Path) -> Result<(), String> {
    let clang_bin = find_llvm_tool("clang")?;

    // `-Wno-override-module` silences a harmless warning when compiling IR that
    // doesn't hardcode a `target triple = ...` header.
    let output = Command::new(&clang_bin)
        .arg("-Wno-override-module")
        .arg(ir_path)
        .arg("-o")
        .arg(output_bin)
        .output()
        .map_err(|e| format!("Failed to execute '{clang_bin}': {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("'{clang_bin}' failed:\n{stderr}"));
    }

    Ok(())
}
