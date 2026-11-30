use crate::LanguageError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TokenKind {
    Repete,
    Finis,
    Scribe,
    Number(u64),
    String(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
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
                            "Ungültige Zeichenfolge: Escape-Zeichen sind nicht erlaubt",
                        ));
                    }
                    value.push(characters[position]);
                    position += 1;
                }

                if position == characters.len() {
                    return Err(LanguageError::new(
                        line_number,
                        format!("String ab Zeichen {} ist nicht abgeschlossen", start + 1),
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
                "finis" => TokenKind::Finis,
                "scribe" => TokenKind::Scribe,
                _ => match word.parse::<u64>() {
                    Ok(number) => TokenKind::Number(number),
                    Err(_) => {
                        return Err(LanguageError::new(
                            line_number,
                            format!("Unbekanntes Wort: {word}"),
                        ));
                    }
                },
            };

            tokens.push(Token {
                kind,
                line: line_number,
            });
        }
    }

    Ok(tokens)
}
