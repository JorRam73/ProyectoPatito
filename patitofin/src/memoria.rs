use std::collections::HashMap;
use crate::ast::Tipo;

// ===================================================================
//  MAPA DE MEMORIA VIRTUAL
// -------------------------------------------------------------------
//  4 segmentos. Dentro de cada uno se separan ENTEROS y FLOTANTES
//  (los dos únicos tipos del lenguaje). Los rangos son pequeños a
//  propósito (como pediste); si un programa de prueba se queda corto,
//  basta con ampliar las constantes de abajo.
//
//   DATA  (globales)            1   - 101
//   CODE  (cuádruplos)          102 - 202
//   STACK (locales + constantes)203 - 303
//   EXTRA (temporales)          304 - 404
// ===================================================================

pub const CODE_BASE: usize = 102; // el primer cuádruplo vive en la dir. 102

// ---- DATA: variables globales (1 - 101) ----
const GLOBAL_ENT_INI:  usize = 1;    const GLOBAL_ENT_FIN:  usize = 50;
const GLOBAL_FLOT_INI: usize = 51;   const GLOBAL_FLOT_FIN: usize = 101;

// ---- STACK: variables locales (203 - 248) + constantes (249 - 303) ----
const LOCAL_ENT_INI:  usize = 203;   const LOCAL_ENT_FIN:  usize = 225;
const LOCAL_FLOT_INI: usize = 226;   const LOCAL_FLOT_FIN: usize = 248;
const CONST_ENT_INI:  usize = 249;   const CONST_ENT_FIN:  usize = 273;
const CONST_FLOT_INI: usize = 274;   const CONST_FLOT_FIN: usize = 298;
const CONST_STR_INI:  usize = 299;   const CONST_STR_FIN:  usize = 303;

// ---- EXTRA: temporales (304 - 404) ----
const TEMP_ENT_INI:  usize = 304;    const TEMP_ENT_FIN:  usize = 354;
const TEMP_FLOT_INI: usize = 355;    const TEMP_FLOT_FIN: usize = 404;

/// Valor de una constante (para poder desplegar la tabla al final).
#[derive(Debug, Clone)]
pub enum ValorConst {
    Ent(i64),
    Flot(f64),
    Str(String),
}

pub struct AdministradorMemoria {
    // contadores "siguiente dirección libre" por categoría/tipo
    g_ent: usize,  g_flot: usize,   // globales      (no se reinician)
    l_ent: usize,  l_flot: usize,   // locales       (se reinician por función)
    t_ent: usize,  t_flot: usize,   // temporales    (se reinician por función)
    c_ent: usize,  c_flot: usize,  c_str: usize, // constantes (no se reinician)

    // deduplicación de constantes: mismo valor -> misma dirección
    mapa_ent:  HashMap<i64, usize>,
    mapa_flot: HashMap<String, usize>, // f64 no es Hash; uso su representación textual
    mapa_str:  HashMap<String, usize>,

    /// dirección -> valor, para imprimir la tabla de constantes
    pub tabla_constantes: HashMap<usize, ValorConst>,
}

impl AdministradorMemoria {
    pub fn new() -> Self {
        AdministradorMemoria {
            g_ent: GLOBAL_ENT_INI, g_flot: GLOBAL_FLOT_INI,
            l_ent: LOCAL_ENT_INI,  l_flot: LOCAL_FLOT_INI,
            t_ent: TEMP_ENT_INI,   t_flot: TEMP_FLOT_INI,
            c_ent: CONST_ENT_INI,  c_flot: CONST_FLOT_INI, c_str: CONST_STR_INI,
            mapa_ent:  HashMap::new(),
            mapa_flot: HashMap::new(),
            mapa_str:  HashMap::new(),
            tabla_constantes: HashMap::new(),
        }
    }

    /// Al entrar a una función, las direcciones locales y temporales
    /// se reciclan (cada función tiene su propio "marco").
    pub fn reiniciar_locales_temporales(&mut self) {
        self.l_ent  = LOCAL_ENT_INI;  self.l_flot = LOCAL_FLOT_INI;
        self.t_ent  = TEMP_ENT_INI;   self.t_flot = TEMP_FLOT_INI;
    }

    // ---------- VARIABLES GLOBALES ----------
    pub fn nueva_global(&mut self, tipo: &Tipo) -> usize {
        match tipo {
            Tipo::Entero   => Self::asignar(&mut self.g_ent,  GLOBAL_ENT_FIN,  "globales enteras"),
            Tipo::Flotante => Self::asignar(&mut self.g_flot, GLOBAL_FLOT_FIN, "globales flotantes"),
        }
    }

    // ---------- VARIABLES LOCALES ----------
    pub fn nueva_local(&mut self, tipo: &Tipo) -> usize {
        match tipo {
            Tipo::Entero   => Self::asignar(&mut self.l_ent,  LOCAL_ENT_FIN,  "locales enteras"),
            Tipo::Flotante => Self::asignar(&mut self.l_flot, LOCAL_FLOT_FIN, "locales flotantes"),
        }
    }

    // ---------- TEMPORALES ----------
    pub fn nueva_temporal(&mut self, tipo: &Tipo) -> usize {
        match tipo {
            Tipo::Entero   => Self::asignar(&mut self.t_ent,  TEMP_ENT_FIN,  "temporales enteras"),
            Tipo::Flotante => Self::asignar(&mut self.t_flot, TEMP_FLOT_FIN, "temporales flotantes"),
        }
    }

    // ---------- CONSTANTES (con deduplicación) ----------
    pub fn constante_entero(&mut self, valor: i64) -> usize {
        if let Some(&dir) = self.mapa_ent.get(&valor) { return dir; }
        let dir = Self::asignar(&mut self.c_ent, CONST_ENT_FIN, "constantes enteras");
        self.mapa_ent.insert(valor, dir);
        self.tabla_constantes.insert(dir, ValorConst::Ent(valor));
        dir
    }

    pub fn constante_flotante(&mut self, valor: f64) -> usize {
        let clave = valor.to_bits().to_string(); // clave estable para el HashMap
        if let Some(&dir) = self.mapa_flot.get(&clave) { return dir; }
        let dir = Self::asignar(&mut self.c_flot, CONST_FLOT_FIN, "constantes flotantes");
        self.mapa_flot.insert(clave, dir);
        self.tabla_constantes.insert(dir, ValorConst::Flot(valor));
        dir
    }

    pub fn constante_letrero(&mut self, valor: &str) -> usize {
        if let Some(&dir) = self.mapa_str.get(valor) { return dir; }
        let dir = Self::asignar(&mut self.c_str, CONST_STR_FIN, "constantes letrero");
        self.mapa_str.insert(valor.to_string(), dir);
        self.tabla_constantes.insert(dir, ValorConst::Str(valor.to_string()));
        dir
    }

    /// Entrega el contador actual y lo avanza; avisa si se desborda el rango.
    fn asignar(contador: &mut usize, limite: usize, categoria: &str) -> usize {
        let dir = *contador;
        if dir > limite {
            eprintln!("ADVERTENCIA: se agotó el espacio de memoria para {}", categoria);
        }
        *contador += 1;
        dir
    }

    pub fn imprimir_constantes(&self) {
        println!("=== TABLA DE CONSTANTES ===");
        let mut entradas: Vec<_> = self.tabla_constantes.iter().collect();
        entradas.sort_by_key(|(dir, _)| **dir);
        for (dir, valor) in entradas {
            match valor {
                ValorConst::Ent(v)  => println!("  {:>3} : {} (entero)",   dir, v),
                ValorConst::Flot(v) => println!("  {:>3} : {} (flotante)", dir, v),
                ValorConst::Str(v)  => println!("  {:>3} : \"{}\" (letrero)", dir, v),
            }
        }
        println!("===========================\n");
    }
}