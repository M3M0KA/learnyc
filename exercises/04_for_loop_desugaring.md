# Exercise 4: `for` Loops via Desugaring (Parser-Only!)

## Goal
Support C-style `for` loops:
```text
for (let i = 0; i < 5; i = i + 1) {
    print(i);
}
```
**without adding anything to `ast.rs` or `codegen.rs`!**

## What You'll Learn
**Desugaring** (syntax sugar): many language features are just a convenient syntax that the parser rewrites into simpler AST nodes that already exist.

A `for (init; cond; step) { body }` loop is equivalent to:
```text
{
    init;
    while cond {
        body;
        step;
    }
}
```
*(Bonus thought: if you also did Exercise 3, what happens if `continue;` appears inside a `for` loop?)*

## Files to Touch
1. **`src/lexer.rs`**: Add `TokenKind::For` keyword.
2. **`src/parser.rs`**:
   - Add `parse_for(&mut self) -> Result<Stmt, String>` (or return `Vec<Stmt>` / wrap in `Stmt::If { cond: Expr::Int(1), ... }` or a `Stmt::Block(Vec<Stmt>)` if you want scoping).
   - Parse `for ( <init> <cond>; <step> ) { <body> }` and construct `Stmt::While`!

## Hints
- Notice `<init>` is a `let` or assignment statement (which already ends with `;`), while `<step>` is an assignment `IDENT = expr` *without* a trailing `;` before `)`.

## Verify & Expected Output
```bash
cargo run -- exercises/04_for_loop.lrn --run
```
Expected stdout:
```text
0
1
2
3
4
```
