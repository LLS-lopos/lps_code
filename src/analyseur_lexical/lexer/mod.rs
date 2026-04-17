mod token;

pub use token::{Token, TokenKind};

use std::iter::Peekable;
use std::str::Chars;

pub struct Lexer {
    source: String,
    chars: Peekable<Chars<'static>>,
    line: usize,
    col: usize,
    pos: usize,
}

impl Lexer {
    pub fn new(source: &str) -> Self {
        let source = source.to_string();
        let chars = unsafe {
            std::mem::transmute::<&str, &'static str>(source.as_str())
                .chars()
                .peekable()
        };
        Self {
            source,
            chars,
            line: 1,
            col: 1,
            pos: 0,
        }
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token>, String> {
        let mut tokens = Vec::new();

        loop {
            self.skip_whitespace();

            if self.pos >= self.source.len() {
                tokens.push(Token::new(TokenKind::Eof, self.line, self.col));
                break;
            }

            let ch = self.peek();
            let token = match ch {
                Some(c) if c.is_alphabetic() || c == '_' => self.read_ident(),
                Some(c) if c.is_ascii_digit() => self.read_number(),
                Some('"') => self.read_string(),
                Some('+') => {
                    self.advance();
                    if self.match_next('=') {
                        Token::new(TokenKind::PlusAssign, self.line, self.col)
                    } else {
                        Token::new(TokenKind::Plus, self.line, self.col)
                    }
                }
                Some('-') => {
                    self.advance();
                    if self.match_next('>') {
                        Token::new(TokenKind::Arrow, self.line, self.col)
                    } else if self.match_next('=') {
                        Token::new(TokenKind::MinusAssign, self.line, self.col)
                    } else {
                        Token::new(TokenKind::Minus, self.line, self.col)
                    }
                }
                Some('*') => {
                    self.advance();
                    if self.match_next('=') {
                        Token::new(TokenKind::StarAssign, self.line, self.col)
                    } else {
                        Token::new(TokenKind::Star, self.line, self.col)
                    }
                }
                Some('/') => {
                    if self.match_next('/') {
                        self.skip_line_comment();
                        continue;
                    }
                    if self.match_next('*') {
                        self.skip_block_comment();
                        continue;
                    }
                    self.advance();
                    if self.match_next('=') {
                        Token::new(TokenKind::SlashAssign, self.line, self.col)
                    } else {
                        Token::new(TokenKind::Slash, self.line, self.col)
                    }
                }
                Some('%') => {
                    self.advance();
                    Token::new(TokenKind::Percent, self.line, self.col)
                }
                Some('=') => {
                    self.advance();
                    if self.match_next('=') {
                        Token::new(TokenKind::DoubleEqual, self.line, self.col)
                    } else {
                        Token::new(TokenKind::Equal, self.line, self.col)
                    }
                }
                Some('!') => {
                    self.advance();
                    if self.match_next('=') {
                        Token::new(TokenKind::NotEqual, self.line, self.col)
                    } else {
                        Token::new(TokenKind::Not, self.line, self.col)
                    }
                }
                Some('<') => {
                    self.advance();
                    if self.match_next('=') {
                        Token::new(TokenKind::LessEqual, self.line, self.col)
                    } else {
                        Token::new(TokenKind::Less, self.line, self.col)
                    }
                }
                Some('>') => {
                    self.advance();
                    if self.match_next('=') {
                        Token::new(TokenKind::GreaterEqual, self.line, self.col)
                    } else {
                        Token::new(TokenKind::Greater, self.line, self.col)
                    }
                }
                Some('&') => {
                    self.advance();
                    if self.match_next('&') {
                        Token::new(TokenKind::And, self.line, self.col)
                    } else {
                        return Err(format!("Unexpected character: &"));
                    }
                }
                Some('|') => {
                    self.advance();
                    if self.match_next('|') {
                        Token::new(TokenKind::Or, self.line, self.col)
                    } else {
                        return Err(format!("Unexpected character: |"));
                    }
                }
                Some('(') => {
                    self.advance();
                    Token::new(TokenKind::LParen, self.line, self.col)
                }
                Some(')') => {
                    self.advance();
                    Token::new(TokenKind::RParen, self.line, self.col)
                }
                Some('{') => {
                    self.advance();
                    Token::new(TokenKind::LBrace, self.line, self.col)
                }
                Some('}') => {
                    self.advance();
                    Token::new(TokenKind::RBrace, self.line, self.col)
                }
                Some('[') => {
                    self.advance();
                    Token::new(TokenKind::LBracket, self.line, self.col)
                }
                Some(']') => {
                    self.advance();
                    Token::new(TokenKind::RBracket, self.line, self.col)
                }
                Some(',') => {
                    self.advance();
                    Token::new(TokenKind::Comma, self.line, self.col)
                }
                Some(':') => {
                    self.advance();
                    Token::new(TokenKind::Colon, self.line, self.col)
                }
                Some(';') => {
                    self.advance();
                    Token::new(TokenKind::Semicolon, self.line, self.col)
                }
                Some('.') => {
                    self.advance();
                    Token::new(TokenKind::Dot, self.line, self.col)
                }
                Some(c) => {
                    return Err(format!(
                        "Unexpected character '{}' at line {}, col {}",
                        c, self.line, self.col
                    ));
                }
                None => {
                    tokens.push(Token::new(TokenKind::Eof, self.line, self.col));
                    break;
                }
            };
            tokens.push(token);
        }

        Ok(tokens)
    }

    fn peek(&self) -> Option<char> {
        self.source[self.pos..].chars().next()
    }

    fn advance(&mut self) -> Option<char> {
        let ch = self.source[self.pos..].chars().next();
        if let Some(c) = ch {
            self.pos += c.len_utf8();
            if c == '\n' {
                self.line += 1;
                self.col = 1;
            } else {
                self.col += 1;
            }
        }
        ch
    }

    fn match_next(&mut self, expected: char) -> bool {
        if self.pos < self.source.len() {
            let next = self.source[self.pos..].chars().nth(0);
            if next == Some(expected) {
                self.advance();
                return true;
            }
        }
        false
    }

    fn skip_whitespace(&mut self) {
        while let Some(c) = self.peek() {
            match c {
                ' ' | '\t' | '\r' => {
                    self.advance();
                }
                '\n' => {
                    self.advance();
                }
                _ => break,
            }
        }
    }

    fn skip_line_comment(&mut self) {
        while let Some(c) = self.peek() {
            if c == '\n' {
                break;
            }
            self.advance();
        }
    }

    fn skip_block_comment(&mut self) {
        let mut depth = 1;
        while depth > 0 {
            match self.peek() {
                None => break,
                Some('*') => {
                    self.advance();
                    if self.match_next('/') {
                        depth -= 1;
                    }
                }
                Some('/') => {
                    self.advance();
                    if self.match_next('*') {
                        depth += 1;
                    }
                }
                Some(_) => {
                    self.advance();
                }
            }
        }
    }

    fn read_ident(&mut self) -> Token {
        let start_col = self.col;
        let mut ident = String::new();

        while let Some(c) = self.peek() {
            if c.is_alphanumeric() || c == '_' {
                ident.push(c);
                self.advance();
            } else {
                break;
            }
        }

        let kind = match ident.as_str() {
            "class" => TokenKind::Class,
            "fn" => TokenKind::Fn,
            "let" => TokenKind::Let,
            "return" => TokenKind::Return,
            "self" => TokenKind::Self_,
            "print" => TokenKind::Print,
            "if" => TokenKind::If,
            "else" => TokenKind::Else,
            "while" => TokenKind::While,
            "for" => TokenKind::For,
            "true" => TokenKind::True,
            "false" => TokenKind::False,
            "null" => TokenKind::Null,
            "int" => TokenKind::Int,
            "float" => TokenKind::Float,
            "string" => TokenKind::String,
            "bool" => TokenKind::Bool,
            "void" => TokenKind::Void,
            _ => TokenKind::Ident(ident),
        };

        Token::new(kind, self.line, start_col)
    }

    fn read_number(&mut self) -> Token {
        let start_col = self.col;
        let mut num = String::new();
        let mut is_float = false;

        while let Some(c) = self.peek() {
            if c.is_ascii_digit() {
                num.push(c);
                self.advance();
            } else if c == '.' && !is_float {
                is_float = true;
                num.push(c);
                self.advance();
            } else {
                break;
            }
        }

        if is_float {
            Token::new(
                TokenKind::FloatLit(num.parse().unwrap()),
                self.line,
                start_col,
            )
        } else {
            Token::new(
                TokenKind::IntLit(num.parse().unwrap()),
                self.line,
                start_col,
            )
        }
    }

    fn read_string(&mut self) -> Token {
        let start_col = self.col;
        self.advance(); // skip opening quote
        let mut s = String::new();

        while let Some(c) = self.peek() {
            if c == '"' {
                self.advance();
                return Token::new(TokenKind::StringLit(s), self.line, start_col);
            } else if c == '\\' {
                self.advance();
                match self.peek() {
                    Some('n') => {
                        s.push('\n');
                        self.advance();
                    }
                    Some('t') => {
                        s.push('\t');
                        self.advance();
                    }
                    Some('\\') => {
                        s.push('\\');
                        self.advance();
                    }
                    Some('"') => {
                        s.push('"');
                        self.advance();
                    }
                    _ => {}
                }
            } else {
                s.push(c);
                self.advance();
            }
        }

        Token::new(TokenKind::StringLit(s), self.line, start_col)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_expression() {
        let mut lexer = Lexer::new("let x = 5 + 3");
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens[0].kind, TokenKind::Let);
        assert_eq!(tokens[1].kind, TokenKind::Ident("x".to_string()));
        assert_eq!(tokens[2].kind, TokenKind::Equal);
        assert_eq!(tokens[3].kind, TokenKind::IntLit(5));
        assert_eq!(tokens[4].kind, TokenKind::Plus);
        assert_eq!(tokens[5].kind, TokenKind::IntLit(3));
    }

    #[test]
    fn test_class_definition() {
        let source = r#"
class Person {
    name: string
    
    fn greet() -> string {
        return "Hello, " + self.name
    }
}
"#;
        let mut lexer = Lexer::new(source);
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens[0].kind, TokenKind::Class);
        assert_eq!(tokens[1].kind, TokenKind::Ident("Person".to_string()));
        assert!(tokens.iter().any(|t| t.kind == TokenKind::Fn));
        assert!(tokens.iter().any(|t| t.kind == TokenKind::Arrow));
        assert!(tokens.iter().any(|t| t.kind == TokenKind::Return));
    }

    #[test]
    fn test_comments() {
        let source = "// single line comment\nlet x = 5";
        let mut lexer = Lexer::new(source);
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens[0].kind, TokenKind::Let);
        assert_eq!(tokens[1].kind, TokenKind::Ident("x".to_string()));
    }
}
