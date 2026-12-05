//! # Stage 1: Lexical Analysis (Lexer)
//!
//! A **lexer** (or scanner/tokenizer) reads raw source text character by
//! character and groups characters into meaningful chunks called **tokens**.
//!
//! For example, the characters `let x = 10 + 2;` become:
//! `[Let, Ident("x"), Eq, Int(10), Plus, Int(2), Semicolon, Eof]`
//!
//! Doing this first makes the parser's job much easier: the parser doesn't have
//! to worry about spaces, newlines, or `// comments`.

/// Every kind of token that can appear in a `.lrn` file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    // --- Keywords (reserved words) ---
    Fn,
    Let,
    If,
    Else,
    While,
    Return,
    Print,

    // --- Identifiers & Literals ---
    Ident(String),
    Int(i64),

    // --- Arithmetic Operators ---
    Plus,  // +
    Minus, // -
    Star,  // *
    Slash, // /

    // --- Assignment & Comparison Operators ---
    Eq,     // =
    EqEq,   // ==
    BangEq, // !=
    Lt,     // <
    LtEq,   // <=
    Gt,     // >
    GtEq,   // >=

    // --- Punctuation / Delimiters ---
    LParen,    // (
    RParen,    // )
    LBrace,    // {
    RBrace,    // }
    Comma,     // ,
    Semicolon, // ;

    /// Marks the end of the file so the parser knows when to stop.
    Eof,
}

/// A single token together with the 1-based line number where it appeared.
/// Keeping `line` lets us print helpful error messages later in the parser.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub line: usize,
}

/// Converts raw `.lrn` source text into a flat `Vec<Token>`.
pub fn tokenize(source: &str) -> Result<Vec<Token>, String> {
    // Convert to a Vec<char> so we can index and look ahead by 1 character cleanly.
    let chars: Vec<char> = source.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;
    let mut line = 1;

    while i < chars.len() {
        let ch = chars[i];

        // 1. Skip whitespace, tracking newlines so error line numbers stay accurate.
        if ch.is_ascii_whitespace() {
            if ch == '\n' {
                line += 1;
            }
            i += 1;
            continue;
        }

        // 2. Skip single-line comments (`// ...` until `\n`).
        if ch == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            i += 2;
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }

        // 3. Numbers: consecutive ASCII digits -> `TokenKind::Int(i64)`.
        if ch.is_ascii_digit() {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            let text: String = chars[start..i].iter().collect();
            let value = text
                .parse::<i64>()
                .map_err(|_| format!("Line {line}: integer literal '{text}' is out of i64 range"))?;
            tokens.push(Token {
                kind: TokenKind::Int(value),
                line,
            });
            continue;
        }

        // 4. Identifiers & Keywords: start with letter or `_`, continue with alphanumeric or `_`.
        if ch.is_ascii_alphabetic() || ch == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let kind = match word.as_str() {
                "fn" => TokenKind::Fn,
                "let" => TokenKind::Let,
                "if" => TokenKind::If,
                "else" => TokenKind::Else,
                "while" => TokenKind::While,
                "return" => TokenKind::Return,
                "print" => TokenKind::Print,
                _ => TokenKind::Ident(word),
            };
            tokens.push(Token { kind, line });
            continue;
        }

        // 5. Two-character operators (we peek at `chars[i + 1]` before consuming).
        let next = chars.get(i + 1).copied();
        let kind = match (ch, next) {
            ('=', Some('=')) => {
                i += 2;
                TokenKind::EqEq
            }
            ('!', Some('=')) => {
                i += 2;
                TokenKind::BangEq
            }
            ('<', Some('=')) => {
                i += 2;
                TokenKind::LtEq
            }
            ('>', Some('=')) => {
                i += 2;
                TokenKind::GtEq
            }
            // 6. Single-character operators and punctuation.
            ('+', _) => {
                i += 1;
                TokenKind::Plus
            }
            ('-', _) => {
                i += 1;
                TokenKind::Minus
            }
            ('*', _) => {
                i += 1;
                TokenKind::Star
            }
            ('/', _) => {
                i += 1;
                TokenKind::Slash
            }
            ('=', _) => {
                i += 1;
                TokenKind::Eq
            }
            ('<', _) => {
                i += 1;
                TokenKind::Lt
            }
            ('>', _) => {
                i += 1;
                TokenKind::Gt
            }
            ('(', _) => {
                i += 1;
                TokenKind::LParen
            }
            (')', _) => {
                i += 1;
                TokenKind::RParen
            }
            ('{', _) => {
                i += 1;
                TokenKind::LBrace
            }
            ('}', _) => {
                i += 1;
                TokenKind::RBrace
            }
            (',', _) => {
                i += 1;
                TokenKind::Comma
            }
            (';', _) => {
                i += 1;
                TokenKind::Semicolon
            }
            _ => {
                return Err(format!("Line {line}: unexpected character '{ch}'"));
            }
        };

        tokens.push(Token { kind, line });
    }

    // Always append an explicit `Eof` token at the end.
    tokens.push(Token {
        kind: TokenKind::Eof,
        line,
    });
    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenizes_basic_program() {
        let src = r#"
            // comment
            fn main() {
                let x = 42;
                if x >= 10 {
                    print(x);
                }
            }
        "#;
        let tokens = tokenize(src).unwrap();
        let kinds: Vec<TokenKind> = tokens.into_iter().map(|t| t.kind).collect();
        assert_eq!(
            kinds,
            vec![
                TokenKind::Fn,
                TokenKind::Ident("main".into()),
                TokenKind::LParen,
                TokenKind::RParen,
                TokenKind::LBrace,
                TokenKind::Let,
                TokenKind::Ident("x".into()),
                TokenKind::Eq,
                TokenKind::Int(42),
                TokenKind::Semicolon,
                TokenKind::If,
                TokenKind::Ident("x".into()),
                TokenKind::GtEq,
                TokenKind::Int(10),
                TokenKind::LBrace,
                TokenKind::Print,
                TokenKind::LParen,
                TokenKind::Ident("x".into()),
                TokenKind::RParen,
                TokenKind::Semicolon,
                TokenKind::RBrace,
                TokenKind::RBrace,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn rejects_unknown_character() {
        let err = tokenize("let x = @;").unwrap_err();
        assert!(err.contains("unexpected character '@'"));
    }
}
