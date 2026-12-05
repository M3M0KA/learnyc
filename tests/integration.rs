use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use learnyc::llvm::{self, OptLevel};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn unique_temp_path(name: &str) -> PathBuf {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    env::temp_dir().join(format!("learny_test_{pid}_{id}_{name}"))
}

/// Compiles `source` at `opt_level`, runs the resulting native binary, and
/// returns `(exit_code, stdout, unoptimized_ir, optimized_ir)`.
fn compile_and_run(source: &str, opt_level: OptLevel) -> (i32, String, String, String) {
    let raw_ir = learnyc::compile_to_ir(source).expect("front-end + IR generation failed");

    let raw_ll = unique_temp_path("raw.ll");
    let opt_ll = unique_temp_path("opt.ll");
    let bin_path = unique_temp_path("bin");

    fs::write(&raw_ll, &raw_ir).unwrap();
    let opt_ir = llvm::optimize_ir(&raw_ll, &opt_ll, opt_level).expect("opt failed");
    llvm::compile_ir_to_binary(&opt_ll, &bin_path).expect("clang failed");

    let output = Command::new(&bin_path)
        .output()
        .expect("failed to run binary");
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let code = output.status.code().unwrap_or(-1);

    let _ = fs::remove_file(&raw_ll);
    let _ = fs::remove_file(&opt_ll);
    let _ = fs::remove_file(&bin_path);

    (code, stdout, raw_ir, opt_ir)
}

#[test]
fn runs_hello_example_at_o0_and_o2() {
    let src = include_str!("../examples/hello.lrn");
    for level in [OptLevel::O0, OptLevel::O2] {
        let (code, stdout, _, _) = compile_and_run(src, level);
        assert_eq!(code, 0);
        assert_eq!(stdout, "42\n");
    }
}

#[test]
fn runs_fibonacci_example_at_o0_and_o2() {
    let src = include_str!("../examples/fibonacci.lrn");
    let expected = "0\n1\n1\n2\n3\n5\n8\n13\n55\n";
    for level in [OptLevel::O0, OptLevel::O2] {
        let (code, stdout, _, _) = compile_and_run(src, level);
        assert_eq!(code, 0);
        assert_eq!(stdout, expected);
    }
}

#[test]
fn optimizes_demo_program_with_llvm() {
    let src = include_str!("../examples/optimize_demo.lrn");
    let (code, stdout, raw_ir, opt_ir) = compile_and_run(src, OptLevel::O2);

    assert_eq!(code, 0);
    assert_eq!(stdout, "57\n");

    // Unoptimized IR uses stack allocas and keeps the dead `999999` literal.
    assert!(raw_ir.contains("alloca i64"));
    assert!(raw_ir.contains("999999"));

    // At -O2, LLVM folds `2 + 3 * 10 + 5 * 5 = 57`, promotes allocas (mem2reg),
    // and eliminates the dead `if 0` branch!
    assert!(!opt_ir.contains("alloca i64"));
    assert!(!opt_ir.contains("999999"));
    assert!(opt_ir.contains("57"));
}

#[test]
fn propagates_return_exit_code_and_comparisons() {
    let src = r#"
        fn main() {
            let a = 5;
            let b = 10;
            if a < b {
                if a == 5 {
                    return 7;
                }
            }
            return 1;
        }
    "#;
    let (code, stdout, _, _) = compile_and_run(src, OptLevel::O2);
    assert_eq!(code, 7);
    assert_eq!(stdout, "");
}

#[test]
fn rejects_errors_cleanly() {
    assert!(learnyc::compile_to_ir("fn main() { return unknown; }").is_err());
    assert!(learnyc::compile_to_ir("fn main() { let x = ; }").is_err());
    assert!(learnyc::compile_to_ir("fn not_main() { return 1; }").is_err());
}
