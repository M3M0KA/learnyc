//! # CLI Driver (`learnyc`)
//!
//! Connects every compiler stage together from command-line arguments:
//! 1. Read `<input.lrn>`
//! 2. `lexer::tokenize`   (optionally print with `--emit-tokens`)
//! 3. `parser::parse`      (optionally print with `--emit-ast`)
//! 4. `codegen::generate_ir` (optionally print with `--emit-ir`)
//! 5. `llvm::optimize_ir`  (optionally print with `--emit-opt-ir`)
//! 6. `llvm::compile_ir_to_binary` -> native executable
//! 7. Optionally execute the binary (`--run`)

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{self, Command};

use learnyc::llvm::OptLevel;
use learnyc::{codegen, lexer, llvm, parser};

struct CliOptions {
    input: PathBuf,
    output: Option<PathBuf>,
    opt_level: OptLevel,
    emit_tokens: bool,
    emit_ast: bool,
    emit_ir: bool,
    emit_opt_ir: bool,
    run: bool,
}

fn print_usage() {
    eprintln!(
        "learnyc - a tiny educational compiler for .lrn files using LLVM\n\
         \n\
         USAGE:\n\
         \x20   learnyc <input.lrn> [OPTIONS]\n\
         \n\
         OPTIONS:\n\
         \x20   -o <file>       Output executable path (default: input stem)\n\
         \x20   -O0             Disable LLVM optimizations\n\
         \x20   -O1             Basic LLVM optimizations\n\
         \x20   -O2             Standard LLVM optimizations (default)\n\
         \x20   -O3             Aggressive LLVM optimizations\n\
         \x20   --emit-tokens   Print tokens from Stage 1 (lexer)\n\
         \x20   --emit-ast      Print AST from Stage 2 (parser)\n\
         \x20   --emit-ir       Print unoptimized LLVM IR from Stage 3 (codegen)\n\
         \x20   --emit-opt-ir   Print optimized LLVM IR from Stage 4 (opt)\n\
         \x20   --run           Run the compiled executable immediately\n\
         \x20   -h, --help      Show this help message"
    );
}

fn parse_args() -> Result<Option<CliOptions>, String> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        print_usage();
        return Ok(None);
    }

    let mut input: Option<PathBuf> = None;
    let mut output: Option<PathBuf> = None;
    let mut opt_level = OptLevel::O2;
    let mut emit_tokens = false;
    let mut emit_ast = false;
    let mut emit_ir = false;
    let mut emit_opt_ir = false;
    let mut run = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                print_usage();
                return Ok(None);
            }
            "-o" => {
                i += 1;
                let path = args
                    .get(i)
                    .ok_or_else(|| "Missing path after '-o'".to_string())?;
                output = Some(PathBuf::from(path));
            }
            "-O0" => opt_level = OptLevel::O0,
            "-O1" => opt_level = OptLevel::O1,
            "-O2" => opt_level = OptLevel::O2,
            "-O3" => opt_level = OptLevel::O3,
            "--emit-tokens" => emit_tokens = true,
            "--emit-ast" => emit_ast = true,
            "--emit-ir" => emit_ir = true,
            "--emit-opt-ir" => emit_opt_ir = true,
            "--run" => run = true,
            flag if flag.starts_with('-') => {
                return Err(format!("Unknown option: '{flag}'"));
            }
            path => {
                if input.is_some() {
                    return Err(format!("Unexpected extra input file: '{path}'"));
                }
                input = Some(PathBuf::from(path));
            }
        }
        i += 1;
    }

    let input = input.ok_or_else(|| "Missing input .lrn file".to_string())?;
    Ok(Some(CliOptions {
        input,
        output,
        opt_level,
        emit_tokens,
        emit_ast,
        emit_ir,
        emit_opt_ir,
        run,
    }))
}

fn run_compiler(opts: CliOptions) -> Result<i32, String> {
    if opts.input.extension().and_then(|e| e.to_str()) != Some("lrn") {
        return Err(format!(
            "Expected a '.lrn' source file, got '{}'",
            opts.input.display()
        ));
    }

    let source = fs::read_to_string(&opts.input)
        .map_err(|e| format!("Failed to read '{}': {e}", opts.input.display()))?;

    // Stage 1: Lexer
    let tokens = lexer::tokenize(&source)?;
    if opts.emit_tokens {
        println!("=== Stage 1: Tokens ===");
        for tok in &tokens {
            println!("  line {:>3}: {:?}", tok.line, tok.kind);
        }
        println!();
    }

    // Stage 2: Parser
    let program = parser::parse(tokens)?;
    if opts.emit_ast {
        println!("=== Stage 2: AST ===");
        println!("{program:#?}");
        println!();
    }

    // Stage 3: Codegen (unoptimized LLVM IR)
    let ir = codegen::generate_ir(&program)?;
    if opts.emit_ir {
        println!("=== Stage 3: Unoptimized LLVM IR ===");
        println!("{ir}");
    }

    // Write intermediate `.ll` files to the OS temp directory so the project
    // directory stays clean.
    let pid = process::id();
    let tmp_dir = env::temp_dir();
    let raw_ir_path = tmp_dir.join(format!("learny_{pid}.ll"));
    let opt_ir_path = tmp_dir.join(format!("learny_{pid}.opt.ll"));

    fs::write(&raw_ir_path, &ir)
        .map_err(|e| format!("Failed to write temp IR '{}': {e}", raw_ir_path.display()))?;

    // Stage 4a: Optimize IR with `opt`
    let opt_result = llvm::optimize_ir(&raw_ir_path, &opt_ir_path, opts.opt_level);
    let _ = fs::remove_file(&raw_ir_path);
    let opt_ir = opt_result?;

    if opts.emit_opt_ir {
        println!(
            "=== Stage 4: Optimized LLVM IR ({}) ===",
            opts.opt_level.as_pass_pipeline()
        );
        println!("{opt_ir}");
    }

    // Determine output binary path (default: `<stem>` in current directory, or
    // in temp dir if `--run` was passed without `-o`? No, standard compiler
    // convention: `./<stem>` unless `-o` is given).
    let output_bin = opts.output.unwrap_or_else(|| {
        let stem = opts
            .input
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("a.out");
        PathBuf::from(stem)
    });

    // Stage 4b: Compile optimized IR to native binary with `clang`
    let compile_result = llvm::compile_ir_to_binary(&opt_ir_path, &output_bin);
    let _ = fs::remove_file(&opt_ir_path);
    compile_result?;

    // Optionally run the compiled executable
    if opts.run {
        // Ensure relative paths without `/` (like `hello`) execute via `./hello`.
        let exec_path: PathBuf = if output_bin.components().count() == 1 {
            Path::new(".").join(&output_bin)
        } else {
            output_bin.clone()
        };

        let status = Command::new(&exec_path)
            .status()
            .map_err(|e| format!("Failed to run '{}': {e}", exec_path.display()))?;
        return Ok(status.code().unwrap_or(1));
    }

    Ok(0)
}

fn main() {
    let opts = match parse_args() {
        Ok(Some(opts)) => opts,
        Ok(None) => return,
        Err(err) => {
            eprintln!("Error: {err}");
            process::exit(1);
        }
    };

    match run_compiler(opts) {
        Ok(code) => process::exit(code),
        Err(err) => {
            eprintln!("Error: {err}");
            process::exit(1);
        }
    }
}
