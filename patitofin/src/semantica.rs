use crate::ast::*;
use crate::cubo_semantico::{tipo_resultado, compatible_asignacion};
use crate::tabla_simbolos::{DirectorioFunciones, ParamInfo};
use crate::memoria::{AdministradorMemoria, CODE_BASE};
use crate::cuadruplos::{Pila, OpCuad, Cuadruplo, FilaCuadruplos};

pub struct AnalizadorSemantico {
    pub directorio: DirectorioFunciones,
    pub errores:    Vec<String>,

    // ---- generación de código intermedio ----
    pub memoria: AdministradorMemoria,
    pub fila:    FilaCuadruplos,

    // PILAS del algoritmo de cuádruplos
    p_operandos:  Pila<usize>,   // direcciones virtuales
    p_tipos:      Pila<Tipo>,    // tipo de cada operando
    p_operadores: Pila<OpCuad>,  // operadores pendientes
    p_saltos:     Pila<usize>,   // índices de cuádruplos a rellenar (backpatch)
}

impl AnalizadorSemantico {
    pub fn new() -> Self {
        AnalizadorSemantico {
            directorio:   DirectorioFunciones::new(),
            errores:      Vec::new(),
            memoria:      AdministradorMemoria::new(),
            fila:         FilaCuadruplos::new(),
            p_operandos:  Pila::new(),
            p_tipos:      Pila::new(),
            p_operadores: Pila::new(),
            p_saltos:     Pila::new(),
        }
    }

    pub fn analizar(&mut self, programa: &Programa) {
        // 1) GOTO inicial: salta el código de las funciones hacia el "inicio".
        let goto_main = self.fila.encolar(Cuadruplo::nuevo(OpCuad::Goto, None, None, None));
        self.p_saltos.push(goto_main);

        // 2) Variables globales -> segmento DATA.
        if let Some(vars) = &programa.vars {
            self.registrar_vars(vars);
        }

        // 3) Cuerpo de cada función (se genera antes que el principal).
        for func in &programa.funcs {
            self.analizar_func(func);
        }

        // 4) Backpatch del GOTO inicial: aquí empieza el cuerpo principal.
        let inicio_main = self.p_saltos.pop().unwrap();
        self.fila.rellenar(inicio_main, self.fila.siguiente_direccion());

        // 5) Cuerpo principal.
        self.analizar_cuerpo(&programa.cuerpo);
    }

    fn analizar_func(&mut self, func: &Func) {
        let params: Vec<ParamInfo> = func.params.iter().enumerate().map(|(i, p)| ParamInfo {
            id:   p.id.clone(),
            tipo: p.tipo.clone(),
            dir:  i,
        }).collect();

        if let Err(e) = self.directorio.entrar_funcion(&func.id, params) {
            self.errores.push(e);
            return;
        }

        // marco nuevo: locales y temporales se reciclan
        self.memoria.reiniciar_locales_temporales();

        // marca dónde empieza el código de esta función (para GOSUB)
        self.directorio.fijar_cuad_inicio(self.fila.siguiente_indice());

        // parámetros como variables locales
        for param in &func.params {
            let dir = self.memoria.nueva_local(&param.tipo);
            if let Err(e) = self.directorio.agregar_var(&param.id, param.tipo.clone(), dir) {
                self.errores.push(e);
            }
        }

        // variables locales
        if let Some(vars) = &func.vars {
            self.registrar_vars(vars);
        }

        self.analizar_cuerpo(&func.cuerpo);

        // fin de función
        self.fila.encolar(Cuadruplo::nuevo(OpCuad::EndFunc, None, None, None));
        self.directorio.salir_funcion();
    }

    fn registrar_vars(&mut self, vars: &VarsDecl) {
        for decl in &vars.decls {
            for id in &decl.ids {
                // global -> DATA ; dentro de función -> STACK (locales)
                let dir = if self.directorio.es_global() {
                    self.memoria.nueva_global(&decl.tipo)
                } else {
                    self.memoria.nueva_local(&decl.tipo)
                };
                if let Err(e) = self.directorio.agregar_var(id, decl.tipo.clone(), dir) {
                    self.errores.push(e);
                }
            }
        }
    }

    fn analizar_cuerpo(&mut self, cuerpo: &Cuerpo) {
        for est in &cuerpo.estatutos {
            self.analizar_estatuto(est);
        }
    }

    fn analizar_estatuto(&mut self, est: &Estatuto) {
        // cada estatuto evalúa sus expresiones por completo: las pilas
        // de expresión arrancan limpias (robusto ante errores previos).
        self.p_operandos.limpiar();
        self.p_tipos.limpiar();
        self.p_operadores.limpiar();

        match est {
            Estatuto::Asigna(a)    => self.gen_asigna(a),
            Estatuto::Condicion(c) => self.gen_condicion(c),
            Estatuto::Ciclo(c)     => self.gen_ciclo(c),
            Estatuto::Imprime(i)   => self.gen_imprime(i),
            Estatuto::Llamada(l)   => self.gen_llamada(l),
        }
    }

    // ============================================================
    //  ESTATUTOS
    // ============================================================

    // ---- asignación: id = expr ; ----
    fn gen_asigna(&mut self, asigna: &Asigna) {
        // dirección y tipo de la variable destino
        let (dir_var, tipo_var) = match self.directorio.buscar_var(&asigna.id) {
            Ok(vi) => (vi.dir, vi.tipo.clone()),
            Err(e) => { self.errores.push(e); return; }
        };

        if self.gen_expresion(&asigna.expr).is_none() { return; }

        let dir_expr  = self.p_operandos.pop().unwrap();
        let tipo_expr = self.p_tipos.pop().unwrap();

        if !compatible_asignacion(&tipo_var, &tipo_expr) {
            self.errores.push(format!(
                "Error de tipos: no se puede asignar {:?} a variable '{}' de tipo {:?}",
                tipo_expr, asigna.id, tipo_var
            ));
            return;
        }

        self.fila.encolar(Cuadruplo::nuevo(
            OpCuad::Asigna, Some(dir_expr), None, Some(dir_var),
        ));
    }

    // ---- condición: si (cond) {..} [sino {..}] ; ----
    fn gen_condicion(&mut self, cond: &Condicion) {
        if self.gen_expresion(&cond.cond).is_none() { return; }
        let dir_cond = self.p_operandos.pop().unwrap();
        let _t = self.p_tipos.pop();

        // GOTOF pendiente
        let gotof = self.fila.encolar(Cuadruplo::nuevo(
            OpCuad::GotoF, Some(dir_cond), None, None,
        ));
        self.p_saltos.push(gotof);

        self.analizar_cuerpo(&cond.entonces);

        if let Some(sino) = &cond.sino {
            // GOTO que salta el bloque "sino"
            let goto = self.fila.encolar(Cuadruplo::nuevo(OpCuad::Goto, None, None, None));
            // el GOTOF cae aquí (inicio del "sino")
            let falso = self.p_saltos.pop().unwrap();
            self.fila.rellenar(falso, self.fila.siguiente_direccion());
            self.p_saltos.push(goto);

            self.analizar_cuerpo(sino);

            let fin = self.p_saltos.pop().unwrap();
            self.fila.rellenar(fin, self.fila.siguiente_direccion());
        } else {
            let falso = self.p_saltos.pop().unwrap();
            self.fila.rellenar(falso, self.fila.siguiente_direccion());
        }
    }

    // ---- ciclo: mientras (cond) haz {..} ; ----
    fn gen_ciclo(&mut self, ciclo: &Ciclo) {
        // punto de retorno: aquí se re-evalúa la condición
        let retorno = self.fila.siguiente_direccion();

        if self.gen_expresion(&ciclo.cond).is_none() { return; }
        let dir_cond = self.p_operandos.pop().unwrap();
        let _t = self.p_tipos.pop();

        let gotof = self.fila.encolar(Cuadruplo::nuevo(
            OpCuad::GotoF, Some(dir_cond), None, None,
        ));
        self.p_saltos.push(gotof);

        self.analizar_cuerpo(&ciclo.cuerpo);

        // GOTO de regreso a re-evaluar la condición
        self.fila.encolar(Cuadruplo::nuevo(OpCuad::Goto, None, None, Some(retorno)));

        let falso = self.p_saltos.pop().unwrap();
        self.fila.rellenar(falso, self.fila.siguiente_direccion());
    }

    // ---- escribe ( items ) ; ----
    fn gen_imprime(&mut self, imp: &Imprime) {
        for item in &imp.items {
            match item {
                ImprimeItem::Expr(e) => {
                    if self.gen_expresion(e).is_some() {
                        let dir = self.p_operandos.pop().unwrap();
                        let _t  = self.p_tipos.pop();
                        self.fila.encolar(Cuadruplo::nuevo(OpCuad::Imprime, None, None, Some(dir)));
                    }
                }
                ImprimeItem::Letrero(s) => {
                    let dir = self.memoria.constante_letrero(s);
                    self.fila.encolar(Cuadruplo::nuevo(OpCuad::Imprime, None, None, Some(dir)));
                }
            }
        }
    }

    // ---- llamada a función: id ( args ) ; ----
    // (versión inicial ERA/PARAM/GOSUB; el manejo completo de retornos
    //  suele cerrarse en la entrega de funciones)
    fn gen_llamada(&mut self, llamada: &Llamada) {
        let func_info = match self.directorio.buscar_funcion(&llamada.id) {
            Some(f) => f.clone(),
            None => {
                self.errores.push(format!("Función '{}' no declarada", llamada.id));
                return;
            }
        };

        if llamada.args.len() != func_info.params.len() {
            self.errores.push(format!(
                "Función '{}': se esperaban {} argumentos, se recibieron {}",
                llamada.id, func_info.params.len(), llamada.args.len()
            ));
            return;
        }

        let inicio = func_info.cuad_inicio.map(|i| CODE_BASE + i);
        self.fila.encolar(Cuadruplo::nuevo(OpCuad::Era, None, None, inicio));

        for (k, (arg, param)) in llamada.args.iter().zip(func_info.params.iter()).enumerate() {
            if self.gen_expresion(arg).is_none() { continue; }
            let dir_arg  = self.p_operandos.pop().unwrap();
            let tipo_arg = self.p_tipos.pop().unwrap();
            if !compatible_asignacion(&param.tipo, &tipo_arg) {
                self.errores.push(format!(
                    "Función '{}', argumento {}: se esperaba {:?}, se recibió {:?}",
                    llamada.id, k + 1, param.tipo, tipo_arg
                ));
            }
            // PARAM: pasa el argumento al k-ésimo parámetro
            self.fila.encolar(Cuadruplo::nuevo(OpCuad::Param, Some(dir_arg), None, Some(k)));
        }

        self.fila.encolar(Cuadruplo::nuevo(OpCuad::Gosub, None, None, inicio));
    }

    // ============================================================
    //  EXPRESIONES  (empujan resultado a p_operandos / p_tipos)
    // ============================================================

    fn gen_expresion(&mut self, expr: &Expresion) -> Option<()> {
        self.gen_exp(&expr.izq)?;
        if let Some((op_rel, exp_der)) = &expr.op_der {
            self.p_operadores.push(OpCuad::from(op_rel));
            self.gen_exp(exp_der)?;
            self.aplicar_operador()?;
        }
        Some(())
    }

    fn gen_exp(&mut self, exp: &Exp) -> Option<()> {
        self.gen_termino(&exp.termino)?;
        for (op, termino) in &exp.resto {
            self.p_operadores.push(OpCuad::from(op));
            self.gen_termino(termino)?;
            self.aplicar_operador()?;
        }
        Some(())
    }

    fn gen_termino(&mut self, termino: &Termino) -> Option<()> {
        self.gen_factor(&termino.factor)?;
        for (op, factor) in &termino.resto {
            self.p_operadores.push(OpCuad::from(op));
            self.gen_factor(factor)?;
            self.aplicar_operador()?;
        }
        Some(())
    }

    fn gen_factor(&mut self, factor: &Factor) -> Option<()> {
        match factor {
            Factor::Paren(expr) => self.gen_expresion(expr),
            Factor::Atom { negativo, atomo } => {
                self.gen_atomo(atomo)?;
                if *negativo {
                    // temp = 0 - operando
                    let dir  = self.p_operandos.pop().unwrap();
                    let tipo = self.p_tipos.pop().unwrap();
                    let cero = match tipo {
                        Tipo::Entero   => self.memoria.constante_entero(0),
                        Tipo::Flotante => self.memoria.constante_flotante(0.0),
                    };
                    let res = self.memoria.nueva_temporal(&tipo);
                    self.fila.encolar(Cuadruplo::nuevo(
                        OpCuad::Resta, Some(cero), Some(dir), Some(res),
                    ));
                    self.p_operandos.push(res);
                    self.p_tipos.push(tipo);
                }
                Some(())
            }
        }
    }

    fn gen_atomo(&mut self, atomo: &Atomo) -> Option<()> {
        match atomo {
            Atomo::CteEnt(n) => {
                let dir = self.memoria.constante_entero(*n);
                self.p_operandos.push(dir);
                self.p_tipos.push(Tipo::Entero);
                Some(())
            }
            Atomo::CteFlot(f) => {
                let dir = self.memoria.constante_flotante(*f);
                self.p_operandos.push(dir);
                self.p_tipos.push(Tipo::Flotante);
                Some(())
            }
            Atomo::Id(id) => {
                match self.directorio.buscar_var(id) {
                    Ok(vi) => {
                        let (dir, tipo) = (vi.dir, vi.tipo.clone());
                        self.p_operandos.push(dir);
                        self.p_tipos.push(tipo);
                        Some(())
                    }
                    Err(e) => { self.errores.push(e); None }
                }
            }
        }
    }

    /// Punto neurálgico: saca operador + 2 operandos, consulta el cubo,
    /// genera el cuádruplo y empuja el temporal resultante.
    fn aplicar_operador(&mut self) -> Option<()> {
        let op       = self.p_operadores.pop().unwrap();
        let der      = self.p_operandos.pop().unwrap();
        let tipo_der = self.p_tipos.pop().unwrap();
        let izq      = self.p_operandos.pop().unwrap();
        let tipo_izq = self.p_tipos.pop().unwrap();

        let tipo_res = match tipo_resultado(&tipo_izq, &op.a_optipo(), &tipo_der) {
            Some(t) => t,
            None => {
                self.errores.push(format!(
                    "Operación inválida: {:?} {} {:?}",
                    tipo_izq, op.simbolo(), tipo_der
                ));
                return None;
            }
        };

        let res = self.memoria.nueva_temporal(&tipo_res);
        self.fila.encolar(Cuadruplo::nuevo(op, Some(izq), Some(der), Some(res)));
        self.p_operandos.push(res);
        self.p_tipos.push(tipo_res);
        Some(())
    }
}