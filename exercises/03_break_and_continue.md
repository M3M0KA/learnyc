# Exercise 3: `break` and `continue` in `while` Loops

## Goal
Support `break;` (exit the innermost `while` loop) and `continue;` (jump to the next iteration's condition check).

## What You'll Learn
How compilers track enclosing control-flow targets (a **loop stack**) during codegen, and how `terminated` prevents invalid LLVM IR after a jump.

## Files to Touch
1. **`src/lexer.rs`**: Add `TokenKind::Break` and `TokenKind::Continue` keywords.
2. **`src/ast.rs`**: Add `Stmt::Break` and `Stmt::Continue`.
3. **`src/parser.rs`**: Parse `break;` and `continue;` in `parse_stmt`.
4. **`src/codegen.rs`**:
   - Add a `loop_stack: Vec<(String, String)>` field to `FnCodegen` storing `(cond_label, end_label)`.
   - Push `(cond_lbl, end_lbl)` before emitting `while.body`, and pop it right after.
   - For `Stmt::Break`: look up `loop_stack.last()`, emit `br label %{end_lbl}`, and set `cg.terminated = true`.
   - For `Stmt::Continue`: look up `loop_stack.last()`, emit `br label %{cond_lbl}`, and set `cg.terminated = true`.
   - Return a friendly error if `break` or `continue` is used outside a `while` loop.

## Verify & Expected Output
```bash
cargo run -- exercises/03_break_continue.lrn --run
```
Expected stdout:
```text
1
2
4
5
```
