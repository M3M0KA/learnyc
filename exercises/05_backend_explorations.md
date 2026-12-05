# Exercise 5: Backend & Assembly Explorations

These open-ended experiments help you understand what happens *after* LLVM IR.

## 1. Inspect the Generated CPU Assembly
Compile `examples/optimize_demo.lrn` and compare the x86-64 assembly at `-O0` vs `-O2`:
```bash
cargo run -- examples/optimize_demo.lrn -O0 -o /tmp/demo_o0
cargo run -- examples/optimize_demo.lrn -O2 -o /tmp/demo_o2
objdump -d -M intel /tmp/demo_o0 | grep -A 30 "<learny_main>:"
objdump -d -M intel /tmp/demo_o2 | grep -A 20 "<learny_main>:"
```
Notice how at `-O2`, `learny_main` collapses into just loading `57` (`0x39`) and calling `printf`!

## 2. Replace `clang` with `llc` + `ld.lld`
Right now, `src/llvm.rs` passes `.ll` IR to `clang`, which runs LLVM codegen and invokes the linker.
Try splitting `compile_ir_to_binary` into two explicit steps:
1. `llc-19 -filetype=obj opt.ll -o out.o` (LLVM IR → ELF object file)
2. `clang-19 out.o -o out` (links `out.o` with `libc` and CRT startup objects)

## 3. Go Deeper: Replace Textual IR with `inkwell`
`learny` emits LLVM IR as a `String` so you can read the `.ll` text directly with zero external dependencies.
Production Rust compilers often use [`inkwell`](https://crates.io/crates/inkwell) (safe Rust bindings to `libLLVM`) to build IR in memory via C-API calls. Try creating a new branch and rewriting `src/codegen.rs` using `inkwell`!
