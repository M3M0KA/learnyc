//! # Abstract Syntax Tree (AST)
//!
//! While the lexer produces a flat list of tokens, the **parser** arranges
//! those tokens into a tree that reflects the grammatical structure of the
//! program. That tree is called the **Abstract Syntax Tree (AST)**.
//!
//! It is "abstract" because syntax details like semicolons, parentheses, and
//! whitespace are gone—only the meaningful structure remains.
//!
//! For example, `1 + 2 * 3` becomes:
//! ```text
//!     Binary(Add)
//!      /       \
//!   Int(1)   Binary(Mul)
//!             /       \
//!          Int(2)    Int(3)
//! ```
//! Notice how multiplication is deeper in the tree, so it gets evaluated first!

/// A complete `learny` program is simply a list of function definitions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    pub functions: Vec<Function>,
}

/// A function definition: `fn name(param1, param2) { body... }`.
/// In `learny`, every parameter and return value has type `i64`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Function {
    pub name: String,
    pub params: Vec<String>,
    pub body: Vec<Stmt>,
}

/// Statements perform actions (declare variables, loop, branch, print, return).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stmt {
    /// `let name = value;`
    Let { name: String, value: Expr },

    /// `name = value;`
    Assign { name: String, value: Expr },

    /// `print(value);`
    Print(Expr),

    /// `if cond { then_body } else { else_body }` (`else_body` is empty if omitted)
    If {
        cond: Expr,
        then_body: Vec<Stmt>,
        else_body: Vec<Stmt>,
    },

    /// `while cond { body }`
    While { cond: Expr, body: Vec<Stmt> },

    /// `return value;`
    Return(Expr),
}

/// Expressions compute an `i64` value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    /// Integer literal, e.g. `42`.
    Int(i64),

    /// Variable reference, e.g. `x`.
    Var(String),

    /// Unary negation, e.g. `-x`.
    UnaryNeg(Box<Expr>),

    /// Binary operation, e.g. `lhs + rhs` or `a < b`.
    Binary {
        op: BinOp,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
    },

    /// Function call, e.g. `fib(n - 1)`.
    Call { name: String, args: Vec<Expr> },
}

/// Supported binary operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add, // +
    Sub, // -
    Mul, // *
    Div, // /
    Eq,  // ==
    Ne,  // !=
    Lt,  // <
    Le,  // <=
    Gt,  // >
    Ge,  // >=
}
