#[derive(Debug, Clone, PartialEq, Copy)]
pub enum Type {
    Int,
    Float,
    Bool,
    Char,
}

#[derive(Debug, Clone, PartialEq, Copy)]
pub enum ArrayKind {
    NotArray,
    Unsized,
    Sized(usize), // float rank[100]
}

#[derive(Debug, Clone, PartialEq, Copy)]
pub struct VarType {
    pub base: Type,
    pub ptr_depth: usize,
    pub array: ArrayKind,
}

#[derive(Debug, Clone, PartialEq, Copy)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Less,
    LessEq,
    Equal,
    NotEq,
    Greater,
    GreaterEq,
    And,
    Or,
}

#[derive(Debug, Clone, PartialEq, Copy)]
pub enum UnOp {
    Abs,
    Floor,
    Ceil,
    Neg,
    Not,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Number(i64),
    Float(f64),
    Bool(bool),
    Var(String),
    Index(Box<Expr>, Box<Expr>),
    BinOp(Box<Expr>, BinOp, Box<Expr>),
    AddrOf(String),   // &x
    Deref(Box<Expr>), // *x
    UnOp(UnOp, Box<Expr>),
    NearAdd(Box<Expr>, Box<Expr>, Box<Expr>), // near_add(a, b, n)
    NearMul(Box<Expr>, Box<Expr>, Box<Expr>), // near_mul(a, b, n)
    NearDot(Box<Expr>, Box<Expr>, Box<Expr>), // near_dot(a, b, n)
    NearChase(Box<Expr>, Box<Expr>),
    ArrayLit(Vec<Expr>),
    Input,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    Decl(VarType, String, Option<Expr>), // Option here to account for no declaration "int x"
    Assign(String, Expr),                // x = e;
    IndexAssign(Expr, Expr, Expr),       // <array>[<index>] = e;
    DerefAssign(Expr, Expr),             // *<pointer> = e;
    If(Expr, Vec<Stmt>, Vec<Stmt>),
    While(Expr, Vec<Stmt>),
    Output(Expr),
    ReadGraph {
        path: String,
        offsets: String,
        edges: String,
        num_verts: String,
        num_edges: String,
    },
}

pub type Program = Vec<Stmt>;
