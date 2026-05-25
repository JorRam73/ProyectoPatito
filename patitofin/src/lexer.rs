use logos::Logos;
#[derive(Logos, Debug, Clone, PartialEq)]
#[logos(skip r"[ \t\n\f]+")]
#[logos(skip r"//[^\n]*")]

pub enum Token {
    //Palabras reservadas
    #[token("programa")] Programa,
    #[token("inicio")]   Inicio,
    #[token("fin")]      Fin,
    #[token("vars")]     Vars,
    #[token("entero")]   Entero,
    #[token("flotante")] Flotante,
    #[token("nula")]     Nula,
    #[token("si")]       Si,
    #[token("sino")]     Sino,
    #[token("mientras")] Mientras,
    #[token("haz")]      Haz,
    #[token("escribe")]  Escribe,

    // Constantes (NUMEROS)
    #[regex(r"[0-9]+\.[0-9]+", |lex| lex.slice().parse::<f64>().ok())]
    CteFlot(f64),

    #[regex(r"[0-9]+", |lex| lex.slice().parse::<i64>().ok())]
    CteEnt(i64),

    #[regex(r#""[^"\n]*""#, |lex| {
        let s = lex.slice();
        Some(s[1..s.len()-1].to_string())
    })]
    Letrero(String),

    // IDS (variables)
    #[regex(r"[a-zA-Z][a-zA-Z0-9_]*", |lex| lex.slice().to_string())]
    Id(String),

    // Operadores relacionales
    #[token("==")] Eq,
    #[token("!=")] Neq,
    #[token("<")]  Lt,
    #[token(">")]  Gt,

    // Operadores aritméticos 
    #[token("+")] Plus,
    #[token("-")] Minus,
    #[token("*")] Star,
    #[token("/")] Slash,

    //Asignación 
    #[token("=")] Assign,

    // Puntuación 
    #[token("(")] LParen,
    #[token(")")] RParen,
    #[token("{")] LBrace,
    #[token("}")] RBrace,
    #[token(",")] Comma,
    #[token(":")] Colon,
    #[token(";")] Semicolon,
}

pub type Spanned<T> = (usize, T, usize);

pub fn tokenizar(source: &str) -> Result<Vec<Spanned<Token>>, String> {
    
    let mut tokens = Vec::new();

    for (token, span) in Token::lexer(source).spanned() {
        match token {
            Ok(tok) => tokens.push((span.start, tok, span.end)),
            Err(_) => {
                let line = source[..span.start].chars().filter(|&c| c == '\n').count() + 1;
                let bad_char = &source[span.start..span.end];
                return Err(format!(
                    "Error léxico en línea {}: carácter inesperado '{}'",
                    line, bad_char
                ));
            }
        }
    }

    Ok(tokens)
}


#[cfg(test)]
mod tests {
    use super::*;

    /// Helper: tokeniza y devuelve solo los tokens (sin spans), fallando si hay error léxico.
    fn lex(src: &str) -> Vec<Token> {
        tokenizar(src)
            .unwrap_or_else(|e| panic!("Error léxico inesperado: {e}"))
            .into_iter()
            .map(|(_, tok, _)| tok)
            .collect()
    }

    // ---------- Palabras reservadas ----------

    #[test]
    fn palabras_reservadas() {
        let src = "programa inicio fin vars entero flotante nula si sino mientras haz escribe";
        assert_eq!(
            lex(src),
            vec![
                Token::Programa, Token::Inicio, Token::Fin, Token::Vars,
                Token::Entero, Token::Flotante, Token::Nula, Token::Si,
                Token::Sino, Token::Mientras, Token::Haz, Token::Escribe,
            ]
        );
    }

    // ---------- IDs vs palabras reservadas (maximal munch) ----------

    #[test]
    fn id_que_empieza_como_keyword_es_id() {
        // "siglo" empieza con "si" pero el match más largo gana -> Id
        assert_eq!(lex("siglo"), vec![Token::Id("siglo".into())]);
        // "programa1" -> Id, no Programa
        assert_eq!(lex("programa1"), vec![Token::Id("programa1".into())]);
        // "vars_x" -> Id
        assert_eq!(lex("vars_x"), vec![Token::Id("vars_x".into())]);
    }

    #[test]
    fn keyword_exacta_gana_sobre_regex_id() {
        // "sino" coincide con token y con regex Id (misma longitud);
        // el token literal tiene prioridad -> Sino
        assert_eq!(lex("sino"), vec![Token::Sino]);
    }

    #[test]
    fn ids_validos() {
        assert_eq!(lex("x"), vec![Token::Id("x".into())]);
        assert_eq!(lex("contador"), vec![Token::Id("contador".into())]);
        assert_eq!(lex("var_2"), vec![Token::Id("var_2".into())]);
        assert_eq!(lex("ABC123"), vec![Token::Id("ABC123".into())]);
    }

    // ---------- Constantes numéricas ----------

    #[test]
    fn enteros() {
        assert_eq!(lex("0"), vec![Token::CteEnt(0)]);
        assert_eq!(lex("42"), vec![Token::CteEnt(42)]);
        assert_eq!(lex("123456"), vec![Token::CteEnt(123456)]);
    }

    #[test]
    fn flotantes() {
        assert_eq!(lex("3.14"), vec![Token::CteFlot(3.14)]);
        assert_eq!(lex("0.5"), vec![Token::CteFlot(0.5)]);
        assert_eq!(lex("100.001"), vec![Token::CteFlot(100.001)]);
    }

    #[test]
    fn flotante_incompleto_se_separa() {
        // "3." no es flotante (la regex exige dígitos a ambos lados):
        // "3" -> CteEnt, "." no es token válido -> error léxico
        assert!(tokenizar("3.").is_err());
        // ".5" tampoco: '.' inicial es inválido
        assert!(tokenizar(".5").is_err());
    }

    // ---------- Letreros (strings) ----------

    #[test]
    fn letreros() {
        assert_eq!(lex(r#""hola""#), vec![Token::Letrero("hola".into())]);
        assert_eq!(lex(r#""""#), vec![Token::Letrero("".into())]);
        assert_eq!(
            lex(r#""hola mundo 123 !@#""#),
            vec![Token::Letrero("hola mundo 123 !@#".into())]
        );
    }

    #[test]
    fn letrero_sin_cerrar_es_error() {
        // No hay comilla de cierre y la regex prohíbe saltos de línea
        assert!(tokenizar("\"sin cerrar").is_err());
        assert!(tokenizar("\"con salto\n\"").is_err());
    }

    // ---------- Operadores ----------

    #[test]
    fn operadores_relacionales() {
        assert_eq!(
            lex("== != < >"),
            vec![Token::Eq, Token::Neq, Token::Lt, Token::Gt]
        );
    }

    #[test]
    fn operadores_aritmeticos_y_asignacion() {
        assert_eq!(
            lex("+ - * / ="),
            vec![Token::Plus, Token::Minus, Token::Star, Token::Slash, Token::Assign]
        );
    }

    #[test]
    fn eq_vs_assign() {
        // "==" debe ser Eq (un token), no dos Assign
        assert_eq!(lex("=="), vec![Token::Eq]);
        assert_eq!(lex("="), vec![Token::Assign]);
        // "===" -> Eq seguido de Assign
        assert_eq!(lex("==="), vec![Token::Eq, Token::Assign]);
    }

    #[test]
    fn puntuacion() {
        assert_eq!(
            lex("( ) { } , : ;"),
            vec![
                Token::LParen, Token::RParen, Token::LBrace, Token::RBrace,
                Token::Comma, Token::Colon, Token::Semicolon,
            ]
        );
    }

    // ---------- Skips: espacios y comentarios ----------

    #[test]
    fn ignora_espacios_y_saltos() {
        assert_eq!(
            lex("  x\t=\n42  "),
            vec![Token::Id("x".into()), Token::Assign, Token::CteEnt(42)]
        );
    }

    #[test]
    fn ignora_comentarios() {
        let src = "x = 1 // esto es un comentario\ny = 2";
        assert_eq!(
            lex(src),
            vec![
                Token::Id("x".into()), Token::Assign, Token::CteEnt(1),
                Token::Id("y".into()), Token::Assign, Token::CteEnt(2),
            ]
        );
    }

    #[test]
    fn entrada_vacia() {
        assert_eq!(lex(""), vec![]);
        assert_eq!(lex("   \n\t // solo comentario\n"), vec![]);
    }

    // ---------- Errores léxicos ----------

    #[test]
    fn caracteres_invalidos() {
        for c in ["@", "?", "#", "$", "&", "!"] {
            assert!(tokenizar(c).is_err(), "esperaba error para {c:?}");
        }
    }

    #[test]
    fn mensaje_de_error_incluye_linea() {
        let src = "x = 1\ny = @";
        let err = tokenizar(src).unwrap_err();
        assert!(err.contains("línea 2"), "mensaje fue: {err}");
        assert!(err.contains('@'), "mensaje fue: {err}");
    }

    // ---------- Verificación de spans ----------

    #[test]
    fn spans_correctos() {
        let toks = tokenizar("x = 42").unwrap();
        assert_eq!(toks[0], (0, Token::Id("x".into()), 1));
        assert_eq!(toks[1], (2, Token::Assign, 3));
        assert_eq!(toks[2], (4, Token::CteEnt(42), 6));
    }

    // ---------- Programa completo ----------

    #[test]
    fn programa_completo() {
        let src = r#"
            programa demo;
            vars
                x, y : entero;
                z : flotante;
            inicio
                x = 5;
                y = x + 10;
                si (x < y) {
                    escribe("mayor", y);
                } sino {
                    z = 3.14;
                };
            fin
        "#;
        // Si no hay error léxico, el programa es válido a nivel de tokens.
        let toks = tokenizar(src).expect("no debería fallar");
        assert!(!toks.is_empty());
        // Comprobaciones puntuales:
        assert_eq!(toks[0].1, Token::Programa);
        assert!(toks.iter().any(|(_, t, _)| *t == Token::Escribe));
        assert!(toks.iter().any(|(_, t, _)| matches!(t, Token::CteFlot(_))));
        assert_eq!(toks.last().unwrap().1, Token::Fin);
    }
}
