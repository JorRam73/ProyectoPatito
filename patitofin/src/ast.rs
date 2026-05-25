// Nodo raíz (PROGRAMA)
#[derive(Debug, Clone)]
pub struct Programa {
    pub id: String,
    pub vars: Option<VarsDecl>,
    pub funcs: Vec<Func>,
    pub cuerpo: Cuerpo,
}

// DeCLARACION DE VARIABLES
#[derive(Debug, Clone)]
pub struct VarsDecl {
    pub decls: Vec<VarDecl>,
}

// mulri decalracion un solo tipo;
#[derive(Debug, Clone)]
pub struct VarDecl {
    pub ids: Vec<String>,
    pub tipo: Tipo,
}

// Tipos 
#[derive(Debug, Clone, PartialEq)]
pub enum Tipo {
    Entero,
    Flotante,
}

// Declaracion de función
#[derive(Debug, Clone)]
pub struct Func {
    pub id: String,
    pub params: Vec<Param>,
    pub vars: Option<VarsDecl>,
    pub cuerpo: Cuerpo,
}

// Parametros de la funcion
#[derive(Debug, Clone)]
pub struct Param {
    pub id: String,
    pub tipo: Tipo,
}

// EStatutos
#[derive(Debug, Clone)]
pub struct Cuerpo {
    pub estatutos: Vec<Estatuto>,
}

// Tipo de estatuto
#[derive(Debug, Clone)]
pub enum Estatuto {
    Asigna(Asigna),
    Condicion(Condicion),
    Ciclo(Ciclo),
    Imprime(Imprime),
    Llamada(Llamada),
}

// Asignacion
#[derive(Debug, Clone)]
pub struct Asigna {
    pub id: String,
    pub expr: Expresion,
}

// si ( expresion ) cuerpo [sino cuerpo] ;
#[derive(Debug, Clone)]
pub struct Condicion {
    pub cond: Expresion,
    pub entonces: Cuerpo,
    pub sino: Option<Cuerpo>,
}

// mientras ( expresion ) haz cuerpo ;
#[derive(Debug, Clone)]
pub struct Ciclo {
    pub cond: Expresion,
    pub cuerpo: Cuerpo,
}

// escribe ( items ) ;
#[derive(Debug, Clone)]
pub struct Imprime {
    pub items: Vec<ImprimeItem>,
}

#[derive(Debug, Clone)]
pub enum ImprimeItem {
    Expr(Expresion),
    Letrero(String),
}

// Llamada a funcion
#[derive(Debug, Clone)]
pub struct Llamada {
    pub id: String,
    pub args: Vec<Expresion>,
}

/// Expresion con comparación opcional
#[derive(Debug, Clone)]
pub struct Expresion {
    pub izq: Exp,
    pub op_der: Option<(OpRel, Exp)>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum OpRel {
    Lt,  // <
    Gt,  // >
    Neq, // !=
    Eq,  // ==
}

/// Suma/resta 
#[derive(Debug, Clone)]
pub struct Exp {
    pub termino: Termino,
    pub resto: Vec<(OpSum, Termino)>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum OpSum {
    Plus,
    Minus,
}

/// Multiplicación/división 
#[derive(Debug, Clone)]
pub struct Termino {
    pub factor: Factor,
    pub resto: Vec<(OpMul, Factor)>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum OpMul {
    Star,
    Slash,
}

/// Factor: átomo con signo opcional, o expresión entre paréntesis
#[derive(Debug, Clone)]
pub enum Factor {
    Atom { negativo: bool, atomo: Atomo },
    Paren(Box<Expresion>),
}

/// Átomo: identificador o constante
#[derive(Debug, Clone)]
pub enum Atomo {
    Id(String),
    CteEnt(i64),
    CteFlot(f64),
}
