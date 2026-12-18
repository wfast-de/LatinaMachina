use crate::LanguageError;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum TokenKind {
    Repete,
    Adde,
    Tolle,
    Praeteri,
    Exi,
    Per,
    Ab,
    Ad,
    Pars,
    Index,
    Prior,
    Newline,
    Indent,
    Dedent,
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
    Collectio,
    Accipit,
    Reddit,
    Redde,
    Numerum,
    Textum,
    Veritatem,
    Collectionem,
    Functio,
    Functionem,
    Cum,
    GreaterThan,
    GreaterThanOrEqual,
    LessThan,
    LessThanOrEqual,
    Inaequalis,
    Aequalis,
    Plus,
    Minus,
    Star,
    Slash,
    LeftParen,
    RightParen,
    Identifier(String),
    FunctionIdentifier(String),
    Number(f64),
    String(String),
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Token {
    pub(crate) kind: TokenKind,
    pub(crate) line: usize,
    pub(crate) column: usize,
    pub(crate) end_column: usize,
}

impl Token {
    pub(crate) fn error(&self, message: impl Into<String>) -> LanguageError {
        LanguageError::at(self.line, self.column, self.end_column, message)
    }
}

pub(crate) fn lex(source: &str) -> Result<Vec<Token>, LanguageError> {
    let mut tokens = Vec::new();
    let mut indentation_levels = vec![0];
    let mut block_comment_indentation = None;
    let mut last_line = 1;

    for (line_index, original_line) in source.lines().enumerate() {
        let line_number = line_index + 1;
        last_line = line_number;
        let original_indentation = original_line
            .chars()
            .take_while(|character| *character == ' ')
            .count();

        if let Some(comment_indentation) = block_comment_indentation {
            if original_line.trim().is_empty() || original_indentation > comment_indentation {
                continue;
            }
            block_comment_indentation = None;
        }

        let line = match comment_start(original_line) {
            Some(position) => {
                let before_comment = &original_line[..position];
                let after_marker = &original_line[position + 1..];
                if before_comment.trim().is_empty() && after_marker.trim().is_empty() {
                    block_comment_indentation = Some(original_indentation);
                    continue;
                }
                before_comment
            }
            None => original_line,
        };
        let characters: Vec<char> = line.chars().collect();

        if let Some(tab_position) = characters.iter().position(|character| *character == '\t') {
            return Err(LanguageError::at(
                line_number,
                tab_position + 1,
                tab_position + 1,
                "Tabulatio non permittitur; spatia ad indentationem adhibe",
            ));
        }

        if characters.iter().all(|character| character.is_whitespace()) {
            continue;
        }

        let indentation = characters
            .iter()
            .take_while(|character| **character == ' ')
            .count();
        let current_indentation = *indentation_levels
            .last()
            .expect("gradus indentationis initialis semper adest");

        if indentation > current_indentation {
            indentation_levels.push(indentation);
            tokens.push(Token {
                kind: TokenKind::Indent,
                line: line_number,
                column: 1,
                end_column: indentation,
            });
        } else if indentation < current_indentation {
            while indentation
                < *indentation_levels
                    .last()
                    .expect("gradus indentationis initialis semper adest")
            {
                indentation_levels.pop();
                tokens.push(Token {
                    kind: TokenKind::Dedent,
                    line: line_number,
                    column: indentation + 1,
                    end_column: indentation + 1,
                });
            }

            if indentation
                != *indentation_levels
                    .last()
                    .expect("gradus indentationis initialis semper adest")
            {
                return Err(LanguageError::at(
                    line_number,
                    indentation + 1,
                    indentation + 1,
                    "Indentatio nullo gradui exteriori respondet",
                ));
            }
        }

        let mut position = indentation;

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
                        return Err(LanguageError::at(
                            line_number,
                            position + 1,
                            position + 1,
                            "Textus invalidus: signa effugii non permittuntur",
                        ));
                    }
                    value.push(characters[position]);
                    position += 1;
                }

                if position == characters.len() {
                    return Err(LanguageError::at(
                        line_number,
                        start + 1,
                        characters.len().max(start + 1),
                        format!("Textus a signo {} non terminatus est", start + 1),
                    ));
                }

                position += 1;
                tokens.push(Token {
                    kind: TokenKind::String(value),
                    line: line_number,
                    column: start + 1,
                    end_column: position,
                });
                continue;
            }

            if characters[position..].starts_with(&['P', 'a', 'r', 's', '-']) {
                let start = position;
                while position < characters.len() && !characters[position].is_whitespace() {
                    position += 1;
                }
                let word: String = characters[start..position].iter().collect();
                return Err(LanguageError::at(
                    line_number,
                    start + 1,
                    position,
                    format!("Vetus nomen ansae non iam permittitur: {word}"),
                ));
            }

            if let Some((kind, width)) = symbol(&characters, position, line_number)? {
                tokens.push(Token {
                    kind,
                    line: line_number,
                    column: position + 1,
                    end_column: position + width,
                });
                position += width;
                continue;
            }

            let start = position;
            while position < characters.len()
                && !characters[position].is_whitespace()
                && characters[position] != '"'
                && (!is_symbol_start(characters[position])
                    || is_exponent_sign(&characters, start, position))
            {
                position += 1;
            }
            let word: String = characters[start..position].iter().collect();

            let kind = match word.as_str() {
                "repete" => TokenKind::Repete,
                "adde" => TokenKind::Adde,
                "tolle" => TokenKind::Tolle,
                "praeteri" => TokenKind::Praeteri,
                "exi" => TokenKind::Exi,
                "per" => TokenKind::Per,
                "ab" => TokenKind::Ab,
                "ad" => TokenKind::Ad,
                "Pars" => TokenKind::Pars,
                "Index" => TokenKind::Index,
                "prior" => TokenKind::Prior,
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
                "collectio" => TokenKind::Collectio,
                "accipit" => TokenKind::Accipit,
                "reddit" => TokenKind::Reddit,
                "redde" => TokenKind::Redde,
                "numerum" => TokenKind::Numerum,
                "textum" => TokenKind::Textum,
                "veritatem" => TokenKind::Veritatem,
                "collectionem" => TokenKind::Collectionem,
                "functio" => TokenKind::Functio,
                "functionem" => TokenKind::Functionem,
                "cum" => TokenKind::Cum,
                "aequalis" => TokenKind::Aequalis,
                "inaequalis" => TokenKind::Inaequalis,
                _ => classify_word(word, line_number, start + 1, position)?,
            };

            tokens.push(Token {
                kind,
                line: line_number,
                column: start + 1,
                end_column: position,
            });
        }

        tokens.push(Token {
            kind: TokenKind::Newline,
            line: line_number,
            column: characters.len() + 1,
            end_column: characters.len() + 1,
        });
    }

    while indentation_levels.len() > 1 {
        indentation_levels.pop();
        tokens.push(Token {
            kind: TokenKind::Dedent,
            line: last_line,
            column: 1,
            end_column: 1,
        });
    }

    Ok(tokens)
}

fn comment_start(line: &str) -> Option<usize> {
    let mut in_string = false;

    for (position, character) in line.char_indices() {
        match character {
            '"' => in_string = !in_string,
            '#' if !in_string => return Some(position),
            _ => {}
        }
    }

    None
}

fn is_symbol_start(character: char) -> bool {
    matches!(
        character,
        '+' | '-' | '*' | '/' | '(' | ')' | '>' | '<' | '=' | '!'
    )
}

fn is_exponent_sign(characters: &[char], start: usize, position: usize) -> bool {
    matches!(characters[position], '+' | '-')
        && position > start
        && matches!(characters[position - 1], 'e' | 'E')
        && matches!(characters[start], '0'..='9' | '.')
}

fn symbol(
    characters: &[char],
    position: usize,
    line: usize,
) -> Result<Option<(TokenKind, usize)>, LanguageError> {
    let current = characters[position];
    let next = characters.get(position + 1).copied();
    let token = match (current, next) {
        ('>', Some('=')) => Some((TokenKind::GreaterThanOrEqual, 2)),
        ('<', Some('=')) => Some((TokenKind::LessThanOrEqual, 2)),
        ('=', Some('=')) => Some((TokenKind::Aequalis, 2)),
        ('!', Some('=')) => Some((TokenKind::Inaequalis, 2)),
        ('>', _) => Some((TokenKind::GreaterThan, 1)),
        ('<', _) => Some((TokenKind::LessThan, 1)),
        ('+', _) => Some((TokenKind::Plus, 1)),
        ('-', _) => Some((TokenKind::Minus, 1)),
        ('*', _) => Some((TokenKind::Star, 1)),
        ('/', _) => Some((TokenKind::Slash, 1)),
        ('(', _) => Some((TokenKind::LeftParen, 1)),
        (')', _) => Some((TokenKind::RightParen, 1)),
        ('=' | '!', _) => {
            return Err(LanguageError::at(
                line,
                position + 1,
                position + 1,
                format!("Signum '{current}' solum non licet"),
            ));
        }
        _ => None,
    };
    Ok(token)
}

fn classify_word(
    word: String,
    line: usize,
    column: usize,
    end_column: usize,
) -> Result<TokenKind, LanguageError> {
    if let Ok(number) = word.parse::<f64>() {
        if number.is_finite() {
            return Ok(TokenKind::Number(number));
        }

        return Err(LanguageError::at(
            line,
            column,
            end_column,
            format!("Numerus finitus esse debet: {word}"),
        ));
    }

    if word.starts_with("Pars-") {
        return Err(LanguageError::at(
            line,
            column,
            end_column,
            format!("Vetus nomen ansae non iam permittitur: {word}"),
        ));
    }

    if word.chars().next().is_some_and(char::is_uppercase) {
        return Ok(TokenKind::Identifier(word));
    }

    if word
        .chars()
        .all(|character| character.is_lowercase() || character.is_ascii_digit() || character == '_')
    {
        return Ok(TokenKind::FunctionIdentifier(word));
    }

    Err(LanguageError::at(
        line,
        column,
        end_column,
        format!(
            "Verbum reservatum ignotum aut nomen dati invalidum: {word}. Nomen dati littera maiuscula incipere debet"
        ),
    ))
}
