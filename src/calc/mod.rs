use std::f64::consts::{E, PI};

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Number(f64),
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Pow,
    LShift,
    RShift,
    Bang,
    LParen,
    RParen,
    Comma,
    Ident(String),
    Eof,
}

fn tokenize(input: &str) -> Result<Vec<Token>, String> {
    let bytes = input.as_bytes();
    let mut i = 0;
    let mut tokens = Vec::new();

    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_whitespace() {
            i += 1;
            continue;
        }

        // Hex literal 0x...
        if b == b'0' && i + 2 < bytes.len() && (bytes[i + 1] == b'x' || bytes[i + 1] == b'X') {
            let start = i + 2;
            let mut end = start;
            while end < bytes.len() && bytes[end].is_ascii_hexdigit() {
                end += 1;
            }
            if end == start {
                return Err("Invalid hex literal".into());
            }
            let val = i64::from_str_radix(&input[start..end], 16)
                .map_err(|e| e.to_string())?;
            tokens.push(Token::Number(val as f64));
            i = end;
            continue;
        }

        // Binary literal 0b...
        if b == b'0' && i + 2 < bytes.len() && (bytes[i + 1] == b'b' || bytes[i + 1] == b'B') {
            let start = i + 2;
            let mut end = start;
            while end < bytes.len() && (bytes[end] == b'0' || bytes[end] == b'1') {
                end += 1;
            }
            if end == start {
                return Err("Invalid binary literal".into());
            }
            let val = i64::from_str_radix(&input[start..end], 2)
                .map_err(|e| e.to_string())?;
            tokens.push(Token::Number(val as f64));
            i = end;
            continue;
        }

        // Number literal (integer, float, optional scientific notation)
        if b.is_ascii_digit() || (b == b'.' && i + 1 < bytes.len() && bytes[i + 1].is_ascii_digit())
        {
            let start = i;
            let mut has_dot = false;
            while i < bytes.len() {
                if bytes[i].is_ascii_digit() {
                    i += 1;
                } else if bytes[i] == b'.' && !has_dot {
                    has_dot = true;
                    i += 1;
                } else {
                    break;
                }
            }
            // Optional scientific exponent e.g. 1.2e3, 1.2e-3, 1.2E+4
            if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
                let save = i;
                i += 1;
                if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
                    i += 1;
                }
                let exp_start = i;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
                if i == exp_start {
                    // Not a valid exponent, rewind
                    i = save;
                }
            }
            let num: f64 = input[start..i].parse().map_err(|_| "Invalid number".to_string())?;
            tokens.push(Token::Number(num));
            continue;
        }

        // Identifiers (including optional "Math." prefix)
        if b.is_ascii_alphabetic() {
            let start = i;
            while i < bytes.len()
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'.' || bytes[i] == b'_')
            {
                i += 1;
            }
            tokens.push(Token::Ident(input[start..i].to_string()));
            continue;
        }

        // Two-character operators
        if i + 1 < bytes.len() {
            match (b, bytes[i + 1]) {
                (b'*', b'*') => {
                    tokens.push(Token::Pow);
                    i += 2;
                    continue;
                }
                (b'<', b'<') => {
                    tokens.push(Token::LShift);
                    i += 2;
                    continue;
                }
                (b'>', b'>') => {
                    tokens.push(Token::RShift);
                    i += 2;
                    continue;
                }
                _ => {}
            }
        }

        // Single-character operators
        let tok = match b {
            b'+' => Token::Plus,
            b'-' => Token::Minus,
            b'*' => Token::Star,
            b'/' => Token::Slash,
            b'%' => Token::Percent,
            b'!' => Token::Bang,
            b'(' => Token::LParen,
            b')' => Token::RParen,
            b',' => Token::Comma,
            _ => return Err(format!("Unexpected character '{}'", b as char)),
        };
        tokens.push(tok);
        i += 1;
    }

    tokens.push(Token::Eof);
    Ok(tokens)
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> &Token {
        self.tokens.get(self.pos).unwrap_or(&Token::Eof)
    }

    fn advance(&mut self) -> Token {
        let tok = self.peek().clone();
        if self.pos < self.tokens.len() {
            self.pos += 1;
        }
        tok
    }

    fn expect(&mut self, expected: Token) -> Result<(), String> {
        if *self.peek() == expected {
            self.advance();
            Ok(())
        } else {
            Err(format!("Expected {:?}, found {:?}", expected, self.peek()))
        }
    }

    fn parse_input(&mut self) -> Result<String, String> {
        // Special top-level formatting wrappers: hex(exp) and bin(exp)
        if let Token::Ident(name) = self.peek() {
            if name == "hex" || name == "bin" {
                let is_hex = name == "hex";
                self.advance();
                self.expect(Token::LParen)?;
                let val = self.parse_shift()?;
                self.expect(Token::RParen)?;
                self.expect(Token::Eof)?;
                if !val.is_finite() {
                    return Err("Non-finite value".into());
                }
                let int_val = val as i64;
                return if is_hex {
                    if int_val >= 0 {
                        Ok(format!("0x{:x}", int_val))
                    } else {
                        Ok(format!("0x{:x}", int_val as i32 as u32))
                    }
                } else if int_val >= 0 {
                    Ok(format!("0b{:b}", int_val))
                } else {
                    Ok(format!("0b{:b}", int_val as i32 as u32))
                };
            }
        }

        let val = self.parse_shift()?;
        self.expect(Token::Eof)?;
        if !val.is_finite() {
            return Err("Result is not finite".into());
        }
        Ok(format_number(val))
    }

    // Precedence (lowest to highest):
    // 1. << >>
    // 2. + -
    // 3. * / %
    // 4. ** (right-associative)
    // 5. unary + -
    // 6. postfix !
    // 7. primary
    fn parse_shift(&mut self) -> Result<f64, String> {
        let mut lhs = self.parse_add_sub()?;
        loop {
            match self.peek() {
                Token::LShift => {
                    self.advance();
                    let rhs = self.parse_add_sub()?;
                    let shift = (rhs as i64).clamp(0, 63) as u32;
                    lhs = ((lhs as i64).wrapping_shl(shift)) as f64;
                }
                Token::RShift => {
                    self.advance();
                    let rhs = self.parse_add_sub()?;
                    let shift = (rhs as i64).clamp(0, 63) as u32;
                    lhs = ((lhs as i64).wrapping_shr(shift)) as f64;
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_add_sub(&mut self) -> Result<f64, String> {
        let mut lhs = self.parse_mul_div()?;
        loop {
            match self.peek() {
                Token::Plus => {
                    self.advance();
                    lhs += self.parse_mul_div()?;
                }
                Token::Minus => {
                    self.advance();
                    lhs -= self.parse_mul_div()?;
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_mul_div(&mut self) -> Result<f64, String> {
        let mut lhs = self.parse_pow()?;
        loop {
            match self.peek() {
                Token::Star => {
                    self.advance();
                    lhs *= self.parse_pow()?;
                }
                Token::Slash => {
                    self.advance();
                    lhs /= self.parse_pow()?;
                }
                Token::Percent => {
                    self.advance();
                    lhs %= self.parse_pow()?;
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_pow(&mut self) -> Result<f64, String> {
        let base = self.parse_unary()?;
        if matches!(self.peek(), Token::Pow) {
            self.advance();
            let exp = self.parse_pow()?;
            Ok(base.powf(exp))
        } else {
            Ok(base)
        }
    }

    fn parse_unary(&mut self) -> Result<f64, String> {
        match self.peek() {
            Token::Minus => {
                self.advance();
                Ok(-self.parse_unary()?)
            }
            Token::Plus => {
                self.advance();
                Ok(self.parse_unary()?)
            }
            _ => self.parse_postfix(),
        }
    }

    fn parse_postfix(&mut self) -> Result<f64, String> {
        let mut val = self.parse_primary()?;
        while matches!(self.peek(), Token::Bang) {
            self.advance();
            val = factorial(val)?;
        }
        Ok(val)
    }

    fn parse_primary(&mut self) -> Result<f64, String> {
        match self.advance() {
            Token::Number(n) => Ok(n),
            Token::LParen => {
                let val = self.parse_shift()?;
                self.expect(Token::RParen)?;
                Ok(val)
            }
            Token::Ident(raw) => {
                let name = raw.strip_prefix("Math.").unwrap_or(&raw);
                match name {
                    "PI" | "pi" => Ok(PI),
                    "E" | "e" => Ok(E),
                    // 1-arg functions
                    "sqrt" | "cbrt" | "log" | "log10" | "exp" | "sin" | "cos" | "tan" | "asin"
                    | "acos" | "atan" | "sinh" | "cosh" | "tanh" | "abs" | "floor" | "round"
                    | "ceil" | "toDegrees" | "toRadians" => {
                        self.expect(Token::LParen)?;
                        let a = self.parse_shift()?;
                        self.expect(Token::RParen)?;
                        Ok(match name {
                            "sqrt" => a.sqrt(),
                            "cbrt" => a.cbrt(),
                            "log" => a.ln(),
                            "log10" => a.log10(),
                            "exp" => a.exp(),
                            "sin" => a.sin(),
                            "cos" => a.cos(),
                            "tan" => a.tan(),
                            "asin" => a.asin(),
                            "acos" => a.acos(),
                            "atan" => a.atan(),
                            "sinh" => a.sinh(),
                            "cosh" => a.cosh(),
                            "tanh" => a.tanh(),
                            "abs" => a.abs(),
                            "floor" => a.floor(),
                            "round" => a.round(),
                            "ceil" => a.ceil(),
                            "toDegrees" => a.to_degrees(),
                            "toRadians" => a.to_radians(),
                            _ => unreachable!(),
                        })
                    }
                    // 2-arg functions
                    "pow" | "atan2" | "hypot" | "max" | "min" => {
                        self.expect(Token::LParen)?;
                        let a = self.parse_shift()?;
                        self.expect(Token::Comma)?;
                        let b = self.parse_shift()?;
                        self.expect(Token::RParen)?;
                        Ok(match name {
                            "pow" => a.powf(b),
                            "atan2" => a.atan2(b),
                            "hypot" => a.hypot(b),
                            "max" => a.max(b),
                            "min" => a.min(b),
                            _ => unreachable!(),
                        })
                    }
                    _ => Err(format!("Unknown identifier '{raw}'")),
                }
            }
            other => Err(format!("Unexpected token {:?}", other)),
        }
    }
}

fn factorial(val: f64) -> Result<f64, String> {
    if !val.is_finite() || val < 0.0 || val > 20.0 {
        return Err("Factorial out of range (0..=20)".into());
    }
    let n = val as u64;
    let mut acc: u64 = 1;
    for i in 2..=n {
        acc = acc.saturating_mul(i);
    }
    Ok(acc as f64)
}

fn format_number(v: f64) -> String {
    if v == 0.0 {
        return "0".to_string();
    }
    if v.fract() == 0.0 && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        // Trim insignificant floating representation artifacts slightly while keeping precision
        let s = format!("{v}");
        s.strip_suffix(".0").unwrap_or(&s).to_string()
    }
}

pub fn calculate(expression: &str) -> Result<String, String> {
    let trimmed = expression.trim();
    if trimmed.is_empty() {
        return Err("Empty expression".into());
    }
    let tokens = tokenize(trimmed)?;
    let mut parser = Parser::new(tokens);
    parser.parse_input()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_arithmetic() {
        assert_eq!(calculate("1+1").unwrap(), "2");
        assert_eq!(calculate("2 + 3 * 4").unwrap(), "14");
        assert_eq!(calculate("(2 + 3) * 4").unwrap(), "20");
        assert_eq!(calculate("10 / 4").unwrap(), "2.5");
        assert_eq!(calculate("10 % 3").unwrap(), "1");
        assert_eq!(calculate("-5 + 3").unwrap(), "-2");
    }

    #[test]
    fn test_pow_shift_factorial() {
        assert_eq!(calculate("2**3").unwrap(), "8");
        assert_eq!(calculate("2**3**2").unwrap(), "512");
        assert_eq!(calculate("1 << 4").unwrap(), "16");
        assert_eq!(calculate("32 >> 2").unwrap(), "8");
        assert_eq!(calculate("5!").unwrap(), "120");
    }

    #[test]
    fn test_literals_and_bases() {
        assert_eq!(calculate("0xff").unwrap(), "255");
        assert_eq!(calculate("0b1010").unwrap(), "10");
        assert_eq!(calculate("hex(255)").unwrap(), "0xff");
        assert_eq!(calculate("bin(7)").unwrap(), "0b111");
        assert_eq!(calculate("1.5e2").unwrap(), "150");
        assert_eq!(calculate("1e-2").unwrap(), "0.01");
    }

    #[test]
    fn test_math_functions() {
        assert_eq!(calculate("sqrt(16)").unwrap(), "4");
        assert_eq!(calculate("Math.cbrt(27)").unwrap(), "3");
        assert_eq!(calculate("pow(2, 10)").unwrap(), "1024");
        assert_eq!(calculate("max(3, 9)").unwrap(), "9");
        assert_eq!(calculate("min(3, 9)").unwrap(), "3");
        assert_eq!(calculate("abs(-42)").unwrap(), "42");
        assert_eq!(calculate("floor(2.9)").unwrap(), "2");
        assert_eq!(calculate("ceil(2.1)").unwrap(), "3");
        assert_eq!(calculate("round(2.5)").unwrap(), "3");
        assert_eq!(calculate("log10(1000)").unwrap(), "3");
        assert_eq!(calculate("toDegrees(pi)").unwrap(), "180");
        assert_eq!(calculate("hypot(3, 4)").unwrap(), "5");
    }

    #[test]
    fn test_invalid_inputs() {
        assert!(calculate("hello world").is_err());
        assert!(calculate("C:\\Windows").is_err());
        assert!(calculate("1 +").is_err());
    }
}
