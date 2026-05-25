mod ast;
mod cubo_semantico;
mod lexer;
mod tabla_simbolos;
mod memoria;
mod cuadruplos;
mod semantica;

#[macro_use]
extern crate lalrpop_util;
lalrpop_mod!(pub patito);

use lexer::tokenizar;
use semantica::AnalizadorSemantico;

fn compilar(nombre: &str, fuente: &str) {
    println!("\n############################################################");
    println!("#  PROGRAMA DE PRUEBA: {}", nombre);
    println!("############################################################");

    // ---------- FASE 1: LÉXICO ----------
    let tokens = match tokenizar(fuente) {
        Ok(t) => t,
        Err(e) => { eprintln!("{}", e); return; }
    };

    // ---------- FASE 2: SINTAXIS ----------
    let parser = patito::ProgramaParser::new();
    let programa = match parser.parse(tokens) {
        Ok(p) => p,
        Err(e) => { eprintln!("Error de sintaxis: {:?}", e); return; }
    };
    println!("Parseo correcto. Programa: '{}'\n", programa.id);

    // ---------- FASE 3: SEMÁNTICA + CUÁDRUPLOS ----------
    let mut analizador = AnalizadorSemantico::new();
    analizador.analizar(&programa);

    if analizador.errores.is_empty() {
        println!("Sin errores semánticos.\n");
    } else {
        println!("Se encontraron {} error(es) semántico(s):", analizador.errores.len());
        for (i, e) in analizador.errores.iter().enumerate() {
            println!("  {}. {}", i + 1, e);
        }
        println!();
    }

    analizador.fila.imprimir();
    analizador.memoria.imprimir_constantes();
}

fn main() {
    // Programa correcto con expresiones, asignaciones, si/sino, mientras y escribe
    let correcto = r#"
        programa correcto;
        vars
            x, y : entero;
            r : flotante;

        inicio {
            x = 5;
            y = 2;
            r = x * 2 + y / 4;
            si (x > y) {
                escribe("x es mayor", x);
            } sino {
                escribe(y);
            };
            mientras (x > 0) haz {
                x = x - 1;
            };
        }
        fin
    "#;
    compilar("correcto", correcto);

    // Mismo demo que ya tenías (incluye errores a propósito)
    let con_errores = r#"
        programa demo;
        vars
            x, y : entero;
            z : flotante;

        nula suma(a : entero, b : entero) {
            a = a + b;
        };

        inicio {
            x = 5;
            z = 3;
            x = 2.5;
            w = 1;
            suma(1, 2);
            suma(1);
            si (x < y) {
                escribe("mayor", x);
            } sino {
                escribe(y);
            };
        }
        fin
    "#;
    compilar("demo", con_errores);
}