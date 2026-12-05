//! # The `learny` Compiler Library
//!
//! `learny` (`.lrn`) is a tiny, single-type (`i64`) imperative programming language
//! built purely for learning how a real compiler works end-to-end:
//!
//! ```text
//!   source (.lrn)
//!       │
//!       ▼  [lexer]     turn raw characters into a stream of Tokens
//!   Vec<Token>
//!       │
//!       ▼  [parser]    check grammar & build an Abstract Syntax Tree (AST)
//!   ast::Program
//!       │
//!       ▼  [codegen]   lower the AST into unoptimized LLVM IR (.ll)
//!   String (LLVM IR)
//!       │
//!       ▼  [llvm]      optimize with `opt` (e.g. -O2) & compile with `clang`
//!   Native Executable
//! ```
//!
//! Each stage lives in its own small, heavily commented module so you can read
//! them in order from `lexer` -> `ast` -> `parser` -> `codegen` -> `llvm`.

pub mod ast;
pub mod codegen;
pub mod lexer;
pub mod llvm;
pub mod parser;

/// Runs the front-end and middle-end IR generator on `source`, returning
/// unoptimized textual LLVM IR.
///
/// This is a convenience helper used by both `main.rs` and integration tests.
pub fn compile_to_ir(source: &str) -> Result<String, String> {
    let tokens = lexer::tokenize(source)?;
    let program = parser::parse(tokens)?;
    codegen::generate_ir(&program)
}
