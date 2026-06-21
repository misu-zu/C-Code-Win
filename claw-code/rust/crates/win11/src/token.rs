use std::borrow::Cow;

/// Lightweight PowerShell tokenizer used to detect dangerous patterns and
/// classify command intent without invoking the full PowerShell parser.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    Word(String),
    String(String, char), // value, quote char
    Operator(String),
    Variable(String),
    Comment(String),
    Newline,
}

/// Split a PowerShell command into coarse tokens. Handles single/double
/// quoted strings and line comments.
#[must_use]
pub fn tokenize(command: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut chars = command.chars().peekable();
    let mut current = String::new();

    while let Some(ch) = chars.next() {
        match ch {
            '\'' | '"' => {
                if !current.is_empty() {
                    tokens.push(Token::Word(std::mem::take(&mut current)));
                }
                if let Some(string) = read_quoted_string(&mut chars, ch) {
                    tokens.push(Token::String(string, ch));
                }
            }
            '#' => {
                if !current.is_empty() {
                    tokens.push(Token::Word(std::mem::take(&mut current)));
                }
                let mut comment = String::new();
                for ch in chars.by_ref() {
                    if ch == '\n' {
                        break;
                    }
                    comment.push(ch);
                }
                tokens.push(Token::Comment(comment));
                tokens.push(Token::Newline);
            }
            '$' => {
                if !current.is_empty() {
                    tokens.push(Token::Word(std::mem::take(&mut current)));
                }
                let mut var = String::from('$');
                while let Some(&next) = chars.peek() {
                    if next.is_alphanumeric() || next == '_' || next == '{' || next == '}' {
                        var.push(next);
                        chars.next();
                    } else {
                        break;
                    }
                }
                tokens.push(Token::Variable(var));
            }
            c if c.is_whitespace() => {
                if !current.is_empty() {
                    tokens.push(Token::Word(std::mem::take(&mut current)));
                }
                if c == '\n' {
                    tokens.push(Token::Newline);
                }
            }
            c => {
                current.push(c);
            }
        }
    }
    if !current.is_empty() {
        tokens.push(Token::Word(current));
    }
    tokens
}

fn read_quoted_string<I>(chars: &mut std::iter::Peekable<I>, quote: char) -> Option<String>
where
    I: Iterator<Item = char>,
{
    let mut value = String::new();
    let mut escaped = false;
    for ch in chars.by_ref() {
        if escaped {
            value.push(ch);
            escaped = false;
            continue;
        }
        if ch == '\\' && quote == '"' {
            escaped = true;
            continue;
        }
        if ch == quote {
            return Some(value);
        }
        value.push(ch);
    }
    // Unterminated string — return what we collected so classification still works.
    Some(value)
}

/// Extract the first "command" token from a PowerShell pipeline, ignoring
/// leading assignments and common prefixes.
#[must_use]
pub fn first_command_token(tokens: &[Token]) -> Option<Cow<'_, str>> {
    let mut iter = tokens.iter();
    while let Some(token) = iter.next() {
        match token {
            Token::Word(w) if w == "&" || w == "." || w == "Invoke-Expression" => continue,
            Token::Word(w) if w.contains('=') => continue,
            Token::Word(w) => return Some(Cow::Borrowed(w)),
            Token::Variable(_) | Token::String(_, _) => return None,
            _ => continue,
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenizes_simple_command() {
        let tokens = tokenize("Get-ChildItem -Path C:\\temp");
        assert!(tokens.iter().any(|t| matches!(t, Token::Word(w) if w == "Get-ChildItem")));
    }

    #[test]
    fn reads_quoted_string() {
        let tokens = tokenize("Write-Host 'hello world'");
        let found = tokens.iter().any(|t| matches!(t, Token::String(s, '\'') if s == "hello world"));
        assert!(found);
    }

    #[test]
    fn first_command_extracted() {
        let tokens = tokenize("Get-Process | Select-Object Name");
        assert_eq!(first_command_token(&tokens), Some(Cow::Borrowed("Get-Process")));
    }
}
