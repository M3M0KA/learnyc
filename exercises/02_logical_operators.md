# Exercise 2: Logical Operators (`!`, `&&`, `||`)

## Goal
Add:
- Unary logical NOT: `!expr` (`1` if `expr == 0`, else `0`)
- Logical AND: `lhs && rhs` (`1` if both nonzero, else `0`, **short-circuiting**)
- Logical OR: `lhs || rhs` (`1` if either nonzero, else `0`, **short-circuiting**)

## What You'll Learn
- Operator precedence (`||` < `&&` < comparisons < `+`/`-` < `*`/`/` < unary `-`/`!`).
- Why `&&` and `||` cannot just be simple arithmetic instructions: **short-circuit evaluation** requires basic blocks and conditional branches in LLVM IR!

## Files to Touch
1. **`src/lexer.rs`**: Add `Bang` (`!`), `AndAnd` (`&&`), `OrOr` (`||`). Notice `!` vs `!=` needs 1-character lookahead (just like `=` vs `==`).
2. **`src/ast.rs`**: Add `Expr::UnaryNot(Box<Expr>)` and `BinOp::And`, `BinOp::Or` (or dedicated `Expr::LogicalAnd` / `Expr::LogicalOr`).
3. **`src/parser.rs`**:
   - Insert `parse_logical_or` -> `parse_logical_and` -> `parse_comparison` in the precedence chain.
   - Handle `TokenKind::Bang` in `parse_unary`.
4. **`src/codegen.rs`**:
   - For `!expr`: `icmp eq i64 %val, 0` then `zext i1 ... to i64`.
   - For `lhs && rhs`: allocate a temporary `alloca i64` result slot (or evaluate `lhs`, branch to `and.rhs` if nonzero else store `0` and jump to `and.end`). Only evaluate `rhs` inside `and.rhs`!

## Hints
- In `02_logical.lrn`, `side_effect()` prints `999` if called. With proper short-circuiting, `0 && side_effect()` and `1 || side_effect()` will **never** print `999`!

## Verify & Expected Output
```bash
cargo run -- exercises/02_logical.lrn --run
```
Expected stdout:
```text
1
0
0
1
```
