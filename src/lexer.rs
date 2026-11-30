use crate::LanguageError;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum TokenKind {
    Repete,
    Praeteri,
    Exi,
    Per,
    Ab,
    Usque,
    Ad,
    Pars(usize),
    Finis,
    Scribe,
    Si,
    Sin,
    Alioquin,
    Est,
    Sunt,
    Verum,
    Falsum,
    Nihil,
    Numerus,
    Textus,
    Veritas,
    GreaterThan,
    GreaterThanOrEqual,
    LessThan,
    LessThanOrEqual,
    NotEqual,
    Aequalis,
    Identifier(String),
    Number(f64),
    String(String),
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Token {
    pub(crate) kind: TokenKind,
    pub(crate) line: usize,
}

pub(crate) fn lex(source: &str) -> Result<Vec<Token>, LanguageError> {
    let mut tokens = Vec::new();

    for (line_index, line) in source.lines().enumerate() {
        let line_number = line_index + 1;
        let characters: Vec<char> = line.chars().collect();
        let mut position = 0;

        while position < characters.len() {
            if characters[position].is_whitespace() {
                position += 1;
                continue;
            }

            if characters[position] == '"' {
                let start = position;
                position += 1;
                let mut value = String::new();

                while position < characters.len() && characters[position] != '"' {
                    if characters[position] == '\\' {
                        return Err(LanguageError::new(
                            line_number,
                            "Textus invalidus: signa effugii non permittuntur",
                        ));
                    }
                    value.push(characters[position]);
                    position += 1;
                }

                if position == characters.len() {
                    return Err(LanguageError::new(
                        line_number,
                        format!("Textus a signo {} non terminatus est", start + 1),
                    ));
                }

                position += 1;
                tokens.push(Token {
                    kind: TokenKind::String(value),
                    line: line_number,
                });
                continue;
            }

            let start = position;
            while position < characters.len() && !characters[position].is_whitespace() {
                position += 1;
            }
            let word: String = characters[start..position].iter().collect();

            let kind = match word.as_str() {
                "repete" => TokenKind::Repete,
                "praeteri" => TokenKind::Praeteri,
                "exi" => TokenKind::Exi,
                "per" => TokenKind::Per,
                "ab" => TokenKind::Ab,
                "usque" => TokenKind::Usque,
                "ad" => TokenKind::Ad,
                "Pars" => TokenKind::Pars(1),
                "finis" => TokenKind::Finis,
                "scribe" => TokenKind::Scribe,
                "si" => TokenKind::Si,
                "sin" => TokenKind::Sin,
                "alioquin" => TokenKind::Alioquin,
                "est" => TokenKind::Est,
                "sunt" => TokenKind::Sunt,
                "verum" => TokenKind::Verum,
                "falsum" => TokenKind::Falsum,
                "nihil" => TokenKind::Nihil,
                "numerus" => TokenKind::Numerus,
                "textus" => TokenKind::Textus,
                "veritas" => TokenKind::Veritas,
                ">" => TokenKind::GreaterThan,
                ">=" => TokenKind::GreaterThanOrEqual,
                "<" => TokenKind::LessThan,
                "<=" => TokenKind::LessThanOrEqual,
                "!=" => TokenKind::NotEqual,
                "aequalis" => TokenKind::Aequalis,
                _ => classify_word(word, line_number)?,
            };

            tokens.push(Token {
                kind,
                line: line_number,
            });
        }
    }

    Ok(tokens)
}

fn classify_word(word: String, line: usize) -> Result<TokenKind, LanguageError> {
    if let Ok(number) = word.parse::<f64>() {
        if number.is_finite() {
            return Ok(TokenKind::Number(number));
        }

        return Err(LanguageError::new(
            line,
            format!("Numerus finitus esse debet: {word}"),
        ));
    }

    if let Some(roman) = word.strip_prefix("Pars-") {
        return parse_roman(roman).map(TokenKind::Pars).ok_or_else(|| {
            LanguageError::new(
                line,
                format!("Nomen ansae reservatum invalidum est: {word}"),
            )
        });
    }

    if word.chars().next().is_some_and(char::is_uppercase) {
        return Ok(TokenKind::Identifier(word));
    }

    Err(LanguageError::new(
        line,
        format!(
            "Verbum reservatum ignotum aut nomen dati invalidum: {word}. Nomen dati littera maiuscula incipere debet"
        ),
    ))
}

fn parse_roman(roman: &str) -> Option<usize> {
    if roman.is_empty() {
        return None;
    }

    const NUMERALS: [(&str, usize); 13] = [
        ("M", 1000),
        ("CM", 900),
        ("D", 500),
        ("CD", 400),
        ("C", 100),
        ("XC", 90),
        ("L", 50),
        ("XL", 40),
        ("X", 10),
        ("IX", 9),
        ("V", 5),
        ("IV", 4),
        ("I", 1),
    ];

    let mut remaining = roman;
    let mut value = 0usize;
    while !remaining.is_empty() {
        let (symbol, amount) = NUMERALS
            .iter()
            .find(|(symbol, _)| remaining.starts_with(symbol))?;
        value = value.checked_add(*amount)?;
        remaining = &remaining[symbol.len()..];
    }

    (format_roman(value) == roman).then_some(value)
}

fn format_roman(mut value: usize) -> String {
    const NUMERALS: [(&str, usize); 13] = [
        ("M", 1000),
        ("CM", 900),
        ("D", 500),
        ("CD", 400),
        ("C", 100),
        ("XC", 90),
        ("L", 50),
        ("XL", 40),
        ("X", 10),
        ("IX", 9),
        ("V", 5),
        ("IV", 4),
        ("I", 1),
    ];

    let mut roman = String::new();
    for (symbol, amount) in NUMERALS {
        while value >= amount {
            roman.push_str(symbol);
            value -= amount;
        }
    }
    roman
}
