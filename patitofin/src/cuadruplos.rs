use crate::ast::{OpSum, OpMul, OpRel};
use crate::cubo_semantico::OpTipo;
use crate::memoria::CODE_BASE;

// ===================================================================
//  PILA genérica (Pila de Operandos, Operadores, Tipos y Saltos)
// ===================================================================
pub struct Pila<T> {
    datos: Vec<T>,
}

impl<T> Pila<T> {
    pub fn new() -> Self { Pila { datos: Vec::new() } }
    pub fn push(&mut self, x: T) { self.datos.push(x); }
    pub fn pop(&mut self) -> Option<T> { self.datos.pop() }
    pub fn tope(&self) -> Option<&T> { self.datos.last() }
    pub fn esta_vacia(&self) -> bool { self.datos.is_empty() }
    pub fn limpiar(&mut self) { self.datos.clear(); }
}

// ===================================================================
//  OPERADOR de cuádruplo
// ===================================================================
#[derive(Debug, Clone, PartialEq)]
pub enum OpCuad {
    // aritméticos
    Suma, Resta, Mult, Div,
    // relacionales
    Menor, Mayor, Igual, Diferente,
    // lineales / control
    Asigna,
    Imprime,
    Goto, GotoF,
    // llamadas a función
    Era, Param, Gosub, EndFunc,
}

impl OpCuad {
    /// Categoría que entiende el cubo semántico.
    pub fn a_optipo(&self) -> OpTipo {
        match self {
            OpCuad::Suma  => OpTipo::Suma,
            OpCuad::Resta => OpTipo::Resta,
            OpCuad::Mult  => OpTipo::Mult,
            OpCuad::Div   => OpTipo::Div,
            _             => OpTipo::Relacion,
        }
    }

    pub fn simbolo(&self) -> &'static str {
        match self {
            OpCuad::Suma     => "+",
            OpCuad::Resta    => "-",
            OpCuad::Mult     => "*",
            OpCuad::Div      => "/",
            OpCuad::Menor    => "<",
            OpCuad::Mayor    => ">",
            OpCuad::Igual    => "==",
            OpCuad::Diferente=> "!=",
            OpCuad::Asigna   => "=",
            OpCuad::Imprime  => "PRINT",
            OpCuad::Goto     => "GOTO",
            OpCuad::GotoF    => "GOTOF",
            OpCuad::Era      => "ERA",
            OpCuad::Param    => "PARAM",
            OpCuad::Gosub    => "GOSUB",
            OpCuad::EndFunc  => "ENDFUNC",
        }
    }
}

impl From<&OpSum> for OpCuad {
    fn from(op: &OpSum) -> Self {
        match op { OpSum::Plus => OpCuad::Suma, OpSum::Minus => OpCuad::Resta }
    }
}
impl From<&OpMul> for OpCuad {
    fn from(op: &OpMul) -> Self {
        match op { OpMul::Star => OpCuad::Mult, OpMul::Slash => OpCuad::Div }
    }
}
impl From<&OpRel> for OpCuad {
    fn from(op: &OpRel) -> Self {
        match op {
            OpRel::Lt  => OpCuad::Menor,
            OpRel::Gt  => OpCuad::Mayor,
            OpRel::Eq  => OpCuad::Igual,
            OpRel::Neq => OpCuad::Diferente,
        }
    }
}

// ===================================================================
//  CUÁDRUPLO  (op, izq, der, resultado)
// ===================================================================
#[derive(Debug, Clone)]
pub struct Cuadruplo {
    pub op:   OpCuad,
    pub izq:  Option<usize>,
    pub der:  Option<usize>,
    pub res:  Option<usize>,
}

impl Cuadruplo {
    pub fn nuevo(op: OpCuad, izq: Option<usize>, der: Option<usize>, res: Option<usize>) -> Self {
        Cuadruplo { op, izq, der, res }
    }
}

// ===================================================================
//  FILA de cuádruplos (FIFO de salida del generador)
// ===================================================================
pub struct FilaCuadruplos {
    pub lista: Vec<Cuadruplo>,
}

impl FilaCuadruplos {
    pub fn new() -> Self { FilaCuadruplos { lista: Vec::new() } }

    /// Encola un cuádruplo y devuelve su índice (0-based) en la fila.
    pub fn encolar(&mut self, c: Cuadruplo) -> usize {
        self.lista.push(c);
        self.lista.len() - 1
    }

    /// Índice (0-based) que tendría el próximo cuádruplo.
    pub fn siguiente_indice(&self) -> usize { self.lista.len() }

    /// Dirección de memoria (CODE segment) del próximo cuádruplo.
    pub fn siguiente_direccion(&self) -> usize { CODE_BASE + self.lista.len() }

    /// Backpatch: rellena el destino de un salto pendiente.
    pub fn rellenar(&mut self, indice: usize, destino: usize) {
        self.lista[indice].res = Some(destino);
    }

    pub fn imprimir(&self) {
        println!("=== FILA DE CUÁDRUPLOS ===");
        let celda = |o: &Option<usize>| match o {
            Some(d) => d.to_string(),
            None    => "_".to_string(),
        };
        for (i, c) in self.lista.iter().enumerate() {
            println!(
                "  {:>3} : ({:<7}, {:>4}, {:>4}, {:>4})",
                CODE_BASE + i,
                c.op.simbolo(),
                celda(&c.izq),
                celda(&c.der),
                celda(&c.res),
            );
        }
        println!("==========================\n");
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::{OpSum, OpMul, OpRel};
    use crate::cubo_semantico::OpTipo;
    use crate::memoria::CODE_BASE;

    // ====================================================
    //  PILA genérica
    // ====================================================

    #[test]
    fn pila_vacia_al_crearse() {
        let p: Pila<i32> = Pila::new();
        assert!(p.esta_vacia());
        assert!(p.tope().is_none());
    }

    #[test]
    fn pila_push_pop_lifo() {
        let mut p = Pila::new();
        p.push(1);
        p.push(2);
        p.push(3);
        assert!(!p.esta_vacia());
        assert_eq!(p.tope(), Some(&3));
        assert_eq!(p.pop(), Some(3));
        assert_eq!(p.pop(), Some(2));
        assert_eq!(p.pop(), Some(1));
        assert_eq!(p.pop(), None);
        assert!(p.esta_vacia());
    }

    #[test]
    fn pila_tope_no_consume() {
        let mut p = Pila::new();
        p.push(10);
        assert_eq!(p.tope(), Some(&10));
        assert_eq!(p.tope(), Some(&10)); // sigue ahí
        assert_eq!(p.pop(), Some(10));
    }

    #[test]
    fn pila_limpiar() {
        let mut p = Pila::new();
        p.push("a");
        p.push("b");
        p.limpiar();
        assert!(p.esta_vacia());
        assert_eq!(p.pop(), None);
    }

    #[test]
    fn pila_funciona_con_optipo() {
        // La pila es genérica: debe servir para tipos del compilador
        let mut p: Pila<OpCuad> = Pila::new();
        p.push(OpCuad::Suma);
        p.push(OpCuad::Mult);
        assert_eq!(p.tope(), Some(&OpCuad::Mult));
        assert_eq!(p.pop(), Some(OpCuad::Mult));
    }

    // ====================================================
    //  OpCuad: conversiones desde operadores del AST
    // ====================================================

    #[test]
    fn opsum_a_opcuad() {
        assert_eq!(OpCuad::from(&OpSum::Plus), OpCuad::Suma);
        assert_eq!(OpCuad::from(&OpSum::Minus), OpCuad::Resta);
    }

    #[test]
    fn opmul_a_opcuad() {
        assert_eq!(OpCuad::from(&OpMul::Star), OpCuad::Mult);
        assert_eq!(OpCuad::from(&OpMul::Slash), OpCuad::Div);
    }

    #[test]
    fn oprel_a_opcuad() {
        assert_eq!(OpCuad::from(&OpRel::Lt), OpCuad::Menor);
        assert_eq!(OpCuad::from(&OpRel::Gt), OpCuad::Mayor);
        assert_eq!(OpCuad::from(&OpRel::Eq), OpCuad::Igual);
        assert_eq!(OpCuad::from(&OpRel::Neq), OpCuad::Diferente);
    }

    // ====================================================
    //  OpCuad -> OpTipo (puente al cubo semántico)
    // ====================================================

    #[test]
    fn aritmeticos_a_optipo() {
        assert_eq!(OpCuad::Suma.a_optipo(), OpTipo::Suma);
        assert_eq!(OpCuad::Resta.a_optipo(), OpTipo::Resta);
        assert_eq!(OpCuad::Mult.a_optipo(), OpTipo::Mult);
        assert_eq!(OpCuad::Div.a_optipo(), OpTipo::Div);
    }

    #[test]
    fn relacionales_a_optipo() {
        for op in [OpCuad::Menor, OpCuad::Mayor, OpCuad::Igual, OpCuad::Diferente] {
            assert_eq!(op.a_optipo(), OpTipo::Relacion, "{op:?}");
        }
    }

    #[test]
    fn control_a_optipo_cae_en_relacion() {
        // El brazo comodín mapea todo lo no aritmético a Relacion.
        // Documenta ese comportamiento (estos ops normalmente no consultan el cubo).
        for op in [OpCuad::Asigna, OpCuad::Goto, OpCuad::GotoF, OpCuad::Imprime] {
            assert_eq!(op.a_optipo(), OpTipo::Relacion, "{op:?}");
        }
    }

    // ====================================================
    //  OpCuad::simbolo
    // ====================================================

    #[test]
    fn simbolos_correctos() {
        assert_eq!(OpCuad::Suma.simbolo(), "+");
        assert_eq!(OpCuad::Resta.simbolo(), "-");
        assert_eq!(OpCuad::Mult.simbolo(), "*");
        assert_eq!(OpCuad::Div.simbolo(), "/");
        assert_eq!(OpCuad::Menor.simbolo(), "<");
        assert_eq!(OpCuad::Mayor.simbolo(), ">");
        assert_eq!(OpCuad::Igual.simbolo(), "==");
        assert_eq!(OpCuad::Diferente.simbolo(), "!=");
        assert_eq!(OpCuad::Asigna.simbolo(), "=");
        assert_eq!(OpCuad::Imprime.simbolo(), "PRINT");
        assert_eq!(OpCuad::Goto.simbolo(), "GOTO");
        assert_eq!(OpCuad::GotoF.simbolo(), "GOTOF");
        assert_eq!(OpCuad::Era.simbolo(), "ERA");
        assert_eq!(OpCuad::Param.simbolo(), "PARAM");
        assert_eq!(OpCuad::Gosub.simbolo(), "GOSUB");
        assert_eq!(OpCuad::EndFunc.simbolo(), "ENDFUNC");
    }

    // ====================================================
    //  Cuadruplo
    // ====================================================

    #[test]
    fn cuadruplo_nuevo_guarda_campos() {
        let c = Cuadruplo::nuevo(OpCuad::Suma, Some(100), Some(101), Some(102));
        assert_eq!(c.op, OpCuad::Suma);
        assert_eq!(c.izq, Some(100));
        assert_eq!(c.der, Some(101));
        assert_eq!(c.res, Some(102));
    }

    #[test]
    fn cuadruplo_con_campos_vacios() {
        // Un GOTO pendiente: solo op, destino sin rellenar
        let c = Cuadruplo::nuevo(OpCuad::Goto, None, None, None);
        assert_eq!(c.op, OpCuad::Goto);
        assert!(c.izq.is_none());
        assert!(c.der.is_none());
        assert!(c.res.is_none());
    }

    // ====================================================
    //  FilaCuadruplos
    // ====================================================

    #[test]
    fn fila_vacia_al_crearse() {
        let f = FilaCuadruplos::new();
        assert_eq!(f.lista.len(), 0);
        assert_eq!(f.siguiente_indice(), 0);
        assert_eq!(f.siguiente_direccion(), CODE_BASE);
    }

    #[test]
    fn encolar_devuelve_indice_creciente() {
        let mut f = FilaCuadruplos::new();
        let i0 = f.encolar(Cuadruplo::nuevo(OpCuad::Suma, Some(1), Some(2), Some(3)));
        let i1 = f.encolar(Cuadruplo::nuevo(OpCuad::Resta, Some(3), Some(4), Some(5)));
        assert_eq!(i0, 0);
        assert_eq!(i1, 1);
        assert_eq!(f.lista.len(), 2);
    }

    #[test]
    fn siguiente_indice_y_direccion_avanzan() {
        let mut f = FilaCuadruplos::new();
        assert_eq!(f.siguiente_indice(), 0);
        assert_eq!(f.siguiente_direccion(), CODE_BASE);

        f.encolar(Cuadruplo::nuevo(OpCuad::Imprime, Some(1), None, None));
        assert_eq!(f.siguiente_indice(), 1);
        assert_eq!(f.siguiente_direccion(), CODE_BASE + 1);

        f.encolar(Cuadruplo::nuevo(OpCuad::Imprime, Some(2), None, None));
        assert_eq!(f.siguiente_indice(), 2);
        assert_eq!(f.siguiente_direccion(), CODE_BASE + 2);
    }

    #[test]
    fn indice_devuelto_coincide_con_siguiente_indice_previo() {
        // El índice que devuelve encolar() debe ser el que siguiente_indice()
        // reportaba justo antes. Esto es clave para el backpatching.
        let mut f = FilaCuadruplos::new();
        for _ in 0..5 {
            let esperado = f.siguiente_indice();
            let real = f.encolar(Cuadruplo::nuevo(OpCuad::Goto, None, None, None));
            assert_eq!(real, esperado);
        }
    }

    // ---------- Backpatching ----------

    #[test]
    fn rellenar_actualiza_destino() {
        let mut f = FilaCuadruplos::new();
        // GOTOF con destino pendiente
        let idx = f.encolar(Cuadruplo::nuevo(OpCuad::GotoF, Some(50), None, None));
        assert_eq!(f.lista[idx].res, None);

        // Más cuádruplos en medio...
        f.encolar(Cuadruplo::nuevo(OpCuad::Asigna, Some(60), None, Some(61)));
        let destino = f.siguiente_direccion();

        // Backpatch
        f.rellenar(idx, destino);
        assert_eq!(f.lista[idx].res, Some(destino));
        // El resto no se tocó
        assert_eq!(f.lista[1].res, Some(61));
    }

    #[test]
    fn patron_backpatch_si_completo() {
        // Simula el patrón típico de un IF:
        //   <evalúa cond>  -> resultado en pila de tipos
        //   GOTOF (cond) ___   <- pendiente
        //   <cuerpo>
        //   destino = aquí
        //   rellenar(gotof, destino)
        let mut f = FilaCuadruplos::new();

        // GOTOF pendiente
        let gotof = f.encolar(Cuadruplo::nuevo(OpCuad::GotoF, Some(120), None, None));

        // cuerpo del if (una asignación)
        f.encolar(Cuadruplo::nuevo(OpCuad::Asigna, Some(130), None, Some(100)));

        // saliendo del if: backpatch al cuádruplo siguiente
        let salida = f.siguiente_direccion();
        f.rellenar(gotof, salida);

        // Verifica que el salto apunta justo después del cuerpo
        assert_eq!(f.lista[gotof].res, Some(salida));
        assert_eq!(salida, CODE_BASE + 2);
    }

    #[test]
    fn fila_completa_tipo_expresion() {
        // a = b + c * d   (direcciones inventadas)
        // tmp1 = c * d
        // tmp2 = b + tmp1
        // a    = tmp2
        let mut f = FilaCuadruplos::new();
        let (b, c, d, a) = (101, 102, 103, 100);
        let (tmp1, tmp2) = (200, 201);

        f.encolar(Cuadruplo::nuevo(OpCuad::Mult, Some(c), Some(d), Some(tmp1)));
        f.encolar(Cuadruplo::nuevo(OpCuad::Suma, Some(b), Some(tmp1), Some(tmp2)));
        f.encolar(Cuadruplo::nuevo(OpCuad::Asigna, Some(tmp2), None, Some(a)));

        assert_eq!(f.lista.len(), 3);
        assert_eq!(f.lista[0].op, OpCuad::Mult);
        assert_eq!(f.lista[1].op, OpCuad::Suma);
        assert_eq!(f.lista[2].op, OpCuad::Asigna);
        assert_eq!(f.lista[2].res, Some(a));
    }
}