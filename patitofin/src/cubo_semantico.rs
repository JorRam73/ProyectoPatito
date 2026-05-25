use crate::ast::{Tipo, OpRel, OpSum, OpMul};

/// Categoría de operador para consultar el cubo
#[derive(Debug, Clone, PartialEq)]
pub enum OpTipo {
    Suma,     // +
    Resta,    // -
    Mult,     // *
    Div,      // /
    Relacion, // < > != ==
}

impl From<&OpSum> for OpTipo {
    fn from(op: &OpSum) -> Self {
        match op {
            OpSum::Plus  => OpTipo::Suma,
            OpSum::Minus => OpTipo::Resta,
        }
    }
}

impl From<&OpMul> for OpTipo {
    fn from(op: &OpMul) -> Self {
        match op {
            OpMul::Star  => OpTipo::Mult,
            OpMul::Slash => OpTipo::Div,
        }
    }
}

impl From<&OpRel> for OpTipo {
    fn from(_: &OpRel) -> Self {
        OpTipo::Relacion
    }
}


// - entero  (+-*/)  entero  = entero
// - entero  (+-*/)  flotante = flotante
// - flotante (+-*/) entero  = flotante
// - flotante (+-*/) flotante = flotante
//  - cualquier tipo (!= == < >) cualquier tipo = (0 o 1)
pub fn tipo_resultado(izq: &Tipo, op: &OpTipo, der: &Tipo) -> Option<Tipo> {
    match op {
        OpTipo::Relacion => {
            Some(Tipo::Entero)
        }
        _ => {
            match (izq, der) {
                (Tipo::Entero,   Tipo::Entero)   => Some(Tipo::Entero),
                (Tipo::Entero,   Tipo::Flotante)  => Some(Tipo::Flotante),
                (Tipo::Flotante, Tipo::Entero)    => Some(Tipo::Flotante),
                (Tipo::Flotante, Tipo::Flotante)  => Some(Tipo::Flotante),
            }
        }
    }
}


// entero → entero OK, 
// flotante → flotante OK
// entero → flotante OK 
// flotante → entero ERROR 
pub fn compatible_asignacion(tipo_var: &Tipo, tipo_expr: &Tipo) -> bool {
    match (tipo_var, tipo_expr) {
        (Tipo::Entero,   Tipo::Entero)   => true,
        (Tipo::Flotante, Tipo::Flotante) => true,
        (Tipo::Flotante, Tipo::Entero)   => true,  // promoción
        (Tipo::Entero,   Tipo::Flotante) => false, // pérdida de precisión
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::{Tipo, OpRel, OpSum, OpMul};

    // ---------- Conversión de operadores a OpTipo ----------

    #[test]
    fn opsum_a_optipo() {
        assert_eq!(OpTipo::from(&OpSum::Plus), OpTipo::Suma);
        assert_eq!(OpTipo::from(&OpSum::Minus), OpTipo::Resta);
    }

    #[test]
    fn opmul_a_optipo() {
        assert_eq!(OpTipo::from(&OpMul::Star), OpTipo::Mult);
        assert_eq!(OpTipo::from(&OpMul::Slash), OpTipo::Div);
    }

    #[test]
    fn oprel_a_optipo() {
        // Todos los relacionales colapsan a Relacion
        assert_eq!(OpTipo::from(&OpRel::Lt), OpTipo::Relacion);
        assert_eq!(OpTipo::from(&OpRel::Gt), OpTipo::Relacion);
        assert_eq!(OpTipo::from(&OpRel::Eq), OpTipo::Relacion);
        assert_eq!(OpTipo::from(&OpRel::Neq), OpTipo::Relacion);
    }

    // ---------- Aritmética: todas las combinaciones por operador ----------

    /// Helper para no repetir las 4 combinaciones en cada operador
    fn checa_aritmetica(op: &OpTipo) {
        assert_eq!(
            tipo_resultado(&Tipo::Entero, op, &Tipo::Entero),
            Some(Tipo::Entero),
            "entero {op:?} entero"
        );
        assert_eq!(
            tipo_resultado(&Tipo::Entero, op, &Tipo::Flotante),
            Some(Tipo::Flotante),
            "entero {op:?} flotante"
        );
        assert_eq!(
            tipo_resultado(&Tipo::Flotante, op, &Tipo::Entero),
            Some(Tipo::Flotante),
            "flotante {op:?} entero"
        );
        assert_eq!(
            tipo_resultado(&Tipo::Flotante, op, &Tipo::Flotante),
            Some(Tipo::Flotante),
            "flotante {op:?} flotante"
        );
    }

    #[test]
    fn suma_todas_combinaciones() {
        checa_aritmetica(&OpTipo::Suma);
    }

    #[test]
    fn resta_todas_combinaciones() {
        checa_aritmetica(&OpTipo::Resta);
    }

    #[test]
    fn mult_todas_combinaciones() {
        checa_aritmetica(&OpTipo::Mult);
    }

    #[test]
    fn div_todas_combinaciones() {
        checa_aritmetica(&OpTipo::Div);
    }

    // ---------- Relacionales: siempre entero (0/1) ----------

    #[test]
    fn relacion_siempre_entero() {
        let combinaciones = [
            (Tipo::Entero, Tipo::Entero),
            (Tipo::Entero, Tipo::Flotante),
            (Tipo::Flotante, Tipo::Entero),
            (Tipo::Flotante, Tipo::Flotante),
        ];
        for (izq, der) in combinaciones {
            assert_eq!(
                tipo_resultado(&izq, &OpTipo::Relacion, &der),
                Some(Tipo::Entero),
                "{izq:?} relacion {der:?}"
            );
        }
    }

    // ---------- Verificación cruzada: operador aritmético no afecta resultado ----------

    #[test]
    fn operador_aritmetico_no_cambia_tipo_resultado() {
        // El tipo de salida depende solo de los operandos, no de cuál de +-*/ sea
        for op in [OpTipo::Suma, OpTipo::Resta, OpTipo::Mult, OpTipo::Div] {
            assert_eq!(
                tipo_resultado(&Tipo::Entero, &op, &Tipo::Entero),
                Some(Tipo::Entero)
            );
            assert_eq!(
                tipo_resultado(&Tipo::Flotante, &op, &Tipo::Flotante),
                Some(Tipo::Flotante)
            );
        }
    }

    // ---------- Compatibilidad de asignación ----------

    #[test]
    fn asignacion_mismo_tipo_ok() {
        assert!(compatible_asignacion(&Tipo::Entero, &Tipo::Entero));
        assert!(compatible_asignacion(&Tipo::Flotante, &Tipo::Flotante));
    }

    #[test]
    fn asignacion_entero_a_flotante_ok() {
        // var flotante = expr entero  -> promoción permitida
        assert!(compatible_asignacion(&Tipo::Flotante, &Tipo::Entero));
    }

    #[test]
    fn asignacion_flotante_a_entero_error() {
        // var entero = expr flotante  -> pérdida de precisión, prohibido
        assert!(!compatible_asignacion(&Tipo::Entero, &Tipo::Flotante));
    }

    // ---------- Tabla completa de asignación (documenta el contrato) ----------

    #[test]
    fn tabla_asignacion_completa() {
        // (tipo_var, tipo_expr, esperado)
        let casos = [
            (Tipo::Entero,   Tipo::Entero,   true),
            (Tipo::Flotante, Tipo::Flotante, true),
            (Tipo::Flotante, Tipo::Entero,   true),
            (Tipo::Entero,   Tipo::Flotante, false),
        ];
        for (var, expr, esperado) in casos {
            assert_eq!(
                compatible_asignacion(&var, &expr),
                esperado,
                "var {var:?} = expr {expr:?}"
            );
        }
    }

    // ---------- Coherencia entre resultado de operación y asignación ----------

    #[test]
    fn resultado_relacion_asignable_a_entero() {
        // El resultado de una comparación es entero y debe poder
        // guardarse en una variable entera
        let res = tipo_resultado(&Tipo::Flotante, &OpTipo::Relacion, &Tipo::Entero).unwrap();
        assert!(compatible_asignacion(&Tipo::Entero, &res));
    }
}