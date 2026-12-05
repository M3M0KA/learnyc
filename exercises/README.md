# `learny` Hands-On Compiler Exercises

Welcome to the `exercises/` folder! Each exercise gives you a small, concrete
feature to add to `learny` so you can practice modifying every stage of a real
compiler (`lexer` → `ast` → `parser` → `codegen` → `llvm`).

## Suggested Order

| # | Exercise | Stages Touched | Test File |
|---|----------|----------------|-----------|
| 1 | [Modulo Operator (`%`)](01_modulo_operator.md) | Lexer, AST, Parser, Codegen | [`01_modulo.lrn`](01_modulo.lrn) |
| 2 | [Logical Operators (`!`, `&&`, `\|\|`)](02_logical_operators.md) | Lexer, AST, Parser, Codegen | [`02_logical.lrn`](02_logical.lrn) |
| 3 | [`break` and `continue`](03_break_and_continue.md) | Lexer, AST, Parser, Codegen | [`03_break_continue.lrn`](03_break_continue.lrn) |
| 4 | [`for` Loops via Desugaring](04_for_loop_desugaring.md) | Lexer, Parser (no codegen!) | [`04_for_loop.lrn`](04_for_loop.lrn) |
| 5 | [Backend & Assembly Explorations](05_backend_explorations.md) | LLVM / `llc` / `lld` / `inkwell` | — |

## Workflow for Each Exercise

1. Read the exercise markdown file.
2. Make your edits in `src/`.
3. Keep existing tests green:
   ```bash
   cargo test
   ```
4. Test your new feature against the matching `.lrn` file:
   ```bash
   cargo run -- exercises/01_modulo.lrn --emit-ir --run
   ```
5. Also test with `-O0` and `-O2` to see how LLVM optimizes your new IR!
