# Exercise 1: Add the Modulo Operator (`%`)

## Goal
Support the remainder/modulo operator `%` (e.g., `10 % 3 == 1`) with the same precedence as `*` and `/`.

## What You'll Learn
How a single new binary operator flows cleanly through every stage of the compiler pipeline.

## Files to Touch
1. **`src/lexer.rs`**: Add `TokenKind::Percent` and match `'%'` in `tokenize`.
2. **`src/ast.rs`**: Add `BinOp::Mod`.
3. **`src/parser.rs`**: Handle `TokenKind::Percent => BinOp::Mod` inside `parse_multiplicative`.
4. **`src/codegen.rs`**: Handle `BinOp::Mod` inside `emit_expr`.

## Hints
- In LLVM IR, signed integer remainder is:
  ```llvm
  %t0 = srem i64 %lhs, %rhs
  ```
- Why `srem` instead of `urem`? Because `learny` integers are signed (`i64`).

## Verify & Expected Output
```bash
cargo run -- exercises/01_modulo.lrn --run
```
Expected stdout:
```text
1
0
2
```
