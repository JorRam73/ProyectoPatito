use std::collections::HashMap;
use crate::ast::Tipo;



#[derive(Debug, Clone)]
pub struct VarInfo {
    pub tipo: Tipo,
    pub dir:  usize,  
}

#[derive(Debug, Clone)]
pub struct TablaVariables {
    vars: HashMap<String, VarInfo>,
}

impl TablaVariables {
    pub fn new() -> Self { TablaVariables { vars: HashMap::new() } }

    pub fn agregar(&mut self, id: &str, tipo: Tipo, dir: usize) -> Result<(), String> {
        if self.vars.contains_key(id) {
            return Err(format!("Variable '{}' doblemente declarada", id));
        }
        self.vars.insert(id.to_string(), VarInfo { tipo, dir });
        Ok(())
    }

    pub fn buscar(&self, id: &str) -> Option<&VarInfo> {
        self.vars.get(id)
    }

    pub fn len(&self) -> usize { self.vars.len() }
}

// Directorio de Funciones 

#[derive(Debug, Clone)]
pub struct ParamInfo {
    pub id:   String,
    pub tipo: Tipo,
    pub dir:  usize,
}

#[derive(Debug, Clone)]
pub struct FuncInfo {
    pub params:      Vec<ParamInfo>,
    pub vars:        TablaVariables,
    pub cuad_inicio: Option<usize>, // índice del 1er cuádruplo del cuerpo (para GOSUB)
}

impl FuncInfo {
    pub fn new(params: Vec<ParamInfo>) -> Self {
        FuncInfo { params, vars: TablaVariables::new(), cuad_inicio: None }
    }
}

#[derive(Debug)]
pub struct DirectorioFunciones {
    funciones:    HashMap<String, FuncInfo>,
    scope_actual: String,
}

impl DirectorioFunciones {
    pub fn new() -> Self {
        let mut dir = DirectorioFunciones {
            funciones:    HashMap::new(),
            scope_actual: "global".to_string(),
        };
        dir.funciones.insert("global".to_string(), FuncInfo::new(vec![]));
        dir
    }

    pub fn entrar_funcion(&mut self, id: &str, params: Vec<ParamInfo>) -> Result<(), String> {
        if self.funciones.contains_key(id) {
            return Err(format!("Función '{}' doblemente declarada", id));
        }
        self.funciones.insert(id.to_string(), FuncInfo::new(params));
        self.scope_actual = id.to_string();
        Ok(())
    }

    pub fn salir_funcion(&mut self) {
        self.scope_actual = "global".to_string();
    }

    pub fn scope_actual(&self) -> &str { &self.scope_actual }

    /// ¿Estamos en el ámbito global (cuerpo principal)?
    pub fn es_global(&self) -> bool { self.scope_actual == "global" }

    /// Registra la dirección del primer cuádruplo de la función actual.
    pub fn fijar_cuad_inicio(&mut self, indice: usize) {
        if let Some(f) = self.funciones.get_mut(&self.scope_actual) {
            f.cuad_inicio = Some(indice);
        }
    }

    /// La dirección virtual ya viene calculada por el administrador de memoria.
    pub fn agregar_var(&mut self, id: &str, tipo: Tipo, dir: usize) -> Result<(), String> {
        let scope = self.scope_actual.clone();
        let tabla = &mut self.funciones.get_mut(&scope).unwrap().vars;
        tabla.agregar(id, tipo, dir)
    }

    pub fn buscar_var(&self, id: &str) -> Result<&VarInfo, String> {
        if let Some(info) = self.funciones[&self.scope_actual].vars.buscar(id) {
            return Ok(info);
        }
        if self.scope_actual != "global" {
            if let Some(info) = self.funciones["global"].vars.buscar(id) {
                return Ok(info);
            }
        }
        Err(format!("Variable '{}' no declarada", id))
    }

    pub fn buscar_funcion(&self, id: &str) -> Option<&FuncInfo> {
        self.funciones.get(id)
    }

    pub fn imprimir(&self) {
        println!("=== DIRECTORIO DE FUNCIONES ===");
        for (nombre, info) in &self.funciones {
            println!("\n  [{}]", nombre);
            for (id, vi) in &info.vars.vars {
                println!("    {} : {:?} @ dir {}", id, vi.tipo, vi.dir);
            }
        }
        println!("================================\n");
    }
}