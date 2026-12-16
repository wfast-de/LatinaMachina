use crate::LanguageError;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum TokenKind {
    Repete,
    Adde,
    Praeteri,
    Exi,
    Per,
    Ab,
    Usque,
    Ad,
    Pars,
    Index,
    Prior,
    Finis,
    Scribe,
    Si,
    Sin,
    Alioquin,
    In,
    Et,
    Vel,
    Aut,
    Non,
    Sit,
    Sint,
    Fit,
    Fiunt,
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
    Inaequalis,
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
                "adde" => TokenKind::Adde,
                "praeteri" => TokenKind::Praeteri,
                "exi" => TokenKind::Exi,
                "per" => TokenKind::Per,
                "ab" => TokenKind::Ab,
                "usque" => TokenKind::Usque,
                "ad" => TokenKind::Ad,
                "Pars" => TokenKind::Pars,
                "Index" => TokenKind::Index,
                "prior" => TokenKind::Prior,
                "finis" => TokenKind::Finis,
                "scribe" => TokenKind::Scribe,
                "si" => TokenKind::Si,
                "sin" => TokenKind::Sin,
                "alioquin" => TokenKind::Alioquin,
                "in" => TokenKind::In,
                "et" => TokenKind::Et,
                "vel" => TokenKind::Vel,
                "aut" => TokenKind::Aut,
                "non" => TokenKind::Non,
                "sit" => TokenKind::Sit,
                "sint" => TokenKind::Sint,
                "fit" => TokenKind::Fit,
                "fiunt" => TokenKind::Fiunt,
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
                "==" => TokenKind::Aequalis,
                "!=" => TokenKind::Inaequalis,
                "aequalis" => TokenKind::Aequalis,
                "inaequalis" => TokenKind::Inaequalis,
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

    if word.starts_with("Pars-") {
        return Err(LanguageError::new(
            line,
            format!("Vetus nomen ansae non iam permittitur: {word}"),
        ));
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
