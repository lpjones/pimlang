// Input: AST from parser
// Output: C code in emulation setup format

// have default headers and libraries at the top
// wrap it in a main function

use pimlang_parser::ast::*;
use std::collections::HashMap;

pub struct PIMLangCompiler {
    scopes: Vec<HashMap<String, VarType>>,
}

impl PIMLangCompiler {
    fn lookup(&self, name: &str) -> &VarType {
        self.scopes
            .iter()
            .rev()
            .find_map(|s| s.get(name))
            .unwrap_or_else(|| panic!("undeclared variable {name}"))
    }

    fn type_of(&self, e: &Expr) -> VarType {
        match e {
            Expr::Number(_) => VarType {
                base: Type::Int,
                ptr_depth: 0,
                array: ArrayKind::NotArray,
            },
            Expr::Float(_) => VarType {
                base: Type::Float,
                ptr_depth: 0,
                array: ArrayKind::NotArray,
            },
            Expr::Bool(_) => VarType {
                base: Type::Bool,
                ptr_depth: 0,
                array: ArrayKind::NotArray,
            },
            Expr::Var(s) => *self.lookup(s),
            Expr::AddrOf(s) => {
                let mut t = *self.lookup(s);
                t.ptr_depth += 1;
                t.array = ArrayKind::NotArray;
                t
            }
            Expr::ArrayLit(exprs) => VarType {
                base: self.type_of(&exprs[0]).base,
                ptr_depth: 0,
                array: ArrayKind::Sized(exprs.len()),
            },
            Expr::Index(e1, e2) => {
                let t2 = self.type_of(e2);
                if t2.base != Type::Int || t2.ptr_depth != 0 || t2.array != ArrayKind::NotArray {
                    panic!("Index must be an Int, got {t2:?} in {e:?}");
                }

                let t1 = self.type_of(e1);
                match t1.array {
                    ArrayKind::Sized(_) | ArrayKind::Unsized => VarType {
                        base: t1.base,
                        ptr_depth: t1.ptr_depth,
                        array: ArrayKind::NotArray,
                    },
                    ArrayKind::NotArray if t1.ptr_depth > 0 => VarType {
                        base: t1.base,
                        ptr_depth: t1.ptr_depth - 1,
                        array: ArrayKind::NotArray,
                    },
                    ArrayKind::NotArray => panic!("cannot index non-array {t1:?} in {e:?}"),
                }
            }
            Expr::BinOp(l, op, r) => {
                let tl = self.type_of(l);
                let tr = self.type_of(r);
                let is_scalar = |t: &VarType| t.ptr_depth == 0 && t.array == ArrayKind::NotArray;
                let scalar = |base| VarType {
                    base,
                    ptr_depth: 0,
                    array: ArrayKind::NotArray,
                };

                match op {
                    BinOp::Less
                    | BinOp::LessEq
                    | BinOp::Equal
                    | BinOp::NotEq
                    | BinOp::Greater
                    | BinOp::GreaterEq
                    | BinOp::And
                    | BinOp::Or => scalar(Type::Bool),
                    BinOp::Mod => {
                        if !(is_scalar(&tl)
                            && is_scalar(&tr)
                            && tl.base == Type::Int
                            && tr.base == Type::Int)
                        {
                            panic!("% needs two ints, got {tl:?} and {tr:?} in {e:?}");
                        }
                        scalar(Type::Int)
                    }
                    // pointer arithmetic
                    BinOp::Add | BinOp::Sub if !is_scalar(&tl) => {
                        if !(is_scalar(&tr) && tr.base == Type::Int) {
                            panic!("pointer arithmetic needs an int offset, got {tr:?} in {e:?}");
                        }
                        match tl.array {
                            ArrayKind::NotArray => tl,
                            _ => VarType {
                                base: tl.base,
                                ptr_depth: tl.ptr_depth + 1,
                                array: ArrayKind::NotArray,
                            },
                        }
                    }
                    BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div => {
                        if !(is_scalar(&tl) && is_scalar(&tr)) {
                            panic!("arithmetic on arrays/pointers not allowed (use near_add/near_mul): {e:?}");
                        }
                        if tl.base == Type::Float || tr.base == Type::Float {
                            scalar(Type::Float)
                        } else {
                            scalar(Type::Int)
                        }
                    }
                }
            }
            Expr::Deref(inner) => {
                let t = self.type_of(inner);
                match t.array {
                    // *arr is arr[0]
                    ArrayKind::Sized(_) | ArrayKind::Unsized => VarType {
                        base: t.base,
                        ptr_depth: t.ptr_depth,
                        array: ArrayKind::NotArray,
                    },
                    ArrayKind::NotArray if t.ptr_depth > 0 => VarType {
                        base: t.base,
                        ptr_depth: t.ptr_depth - 1,
                        array: ArrayKind::NotArray,
                    },
                    ArrayKind::NotArray => panic!("cannot dereference non-pointer {t:?} in {e:?}"),
                }
            }
            Expr::UnOp(op, inner) => {
                let t = self.type_of(inner);
                if t.ptr_depth != 0 || t.array != ArrayKind::NotArray {
                    panic!("unary op on non-scalar {t:?} in {e:?}");
                }
                let base = match op {
                    UnOp::Abs | UnOp::Floor | UnOp::Ceil => Type::Float,
                    UnOp::Neg => t.base,
                    UnOp::Not => Type::Bool,
                };
                VarType {
                    base,
                    ptr_depth: 0,
                    array: ArrayKind::NotArray,
                }
            }
            Expr::NearDot(a, b, n) => {
                let ta = self.type_of(a);
                let tb = self.type_of(b);
                let tn = self.type_of(n);
                if !is_int_scalar(&tn) {
                    panic!("near_dot length must be an int, got {tn:?} in {e:?}");
                }
                if !(is_vec(&ta) && is_vec(&tb)) {
                    panic!("near_dot needs two arrays/pointers, got {ta:?} and {tb:?} in {e:?}");
                }
                if ta.base != tb.base || !(ta.base == Type::Int || ta.base == Type::Float) {
                    panic!("near_dot needs matching int or float operands, got {ta:?} and {tb:?} in {e:?}");
                }
                VarType {
                    base: ta.base,
                    ptr_depth: 0,
                    array: ArrayKind::NotArray,
                }
            }
            Expr::NearChase(p, n) => {
                let tp = self.type_of(p);
                if tp.array != ArrayKind::NotArray {
                    panic!("near_chase needs a pointer, got array {tp:?} in {e:?}");
                }
                let Expr::Number(k) = **n else {
                    panic!("near_chase with a variable depth must be assigned directly: x = near_chase(p, n); in {e:?}");
                };
                if k < 0 || k as usize > tp.ptr_depth {
                    panic!("near_chase depth {k} invalid for {tp:?} in {e:?}");
                }
                VarType {
                    base: tp.base,
                    ptr_depth: tp.ptr_depth - k as usize,
                    array: ArrayKind::NotArray,
                }
            }
            // Input() has no type of its own. the destination supplies it
            Expr::Input => panic!("Input() must be assigned directly: x = Input();"),
            // near_add/near_mul write into a destination array. the destination supplies the type
            Expr::NearAdd(..) | Expr::NearMul(..) => {
                panic!("near_add/near_mul must be assigned directly: x = near_add(a, b); in {e:?}")
            }
        }
    }

    fn suffix(&self, e: &Expr) -> &'static str {
        match self.type_of(e).base {
            Type::Float => "f",
            Type::Int => "i",
            other => panic!("near ops unsupported type {other:?}"),
        }
    }

    fn expr(&self, e: &Expr) -> String {
        match e {
            Expr::Number(i) => i.to_string(),
            // {:?} keeps the decimal point (1.0 not 1) so C doesn't read it as an int
            Expr::Float(x) => format!("{x:?}f"),
            // true/false need <stdbool.h> in the header
            Expr::Bool(b) => b.to_string(),
            Expr::Var(s) => s.clone(),
            Expr::Index(a, i) => format!("({}[{}])", self.expr(a), self.expr(i)),
            Expr::BinOp(l, op, r) => {
                format!("({} {} {})", self.expr(l), c_binop(op), self.expr(r))
            }
            Expr::AddrOf(s) => format!("(&{s})"),
            Expr::Deref(p) => format!("(*{})", self.expr(p)),
            // math functions need <math.h> and -lm
            Expr::UnOp(op, x) => {
                let x = self.expr(x);
                match op {
                    UnOp::Abs => format!("fabsf({x})"),
                    UnOp::Floor => format!("floorf({x})"),
                    UnOp::Ceil => format!("ceilf({x})"),
                    UnOp::Neg => format!("(-{x})"),
                    UnOp::Not => format!("(!{x})"),
                }
            }
            Expr::NearDot(a, b, n) => {
                self.type_of(e); // run the type checks
                format!(
                    "near_dot_{}({}, {}, {})",
                    self.suffix(a),
                    self.expr(a),
                    self.expr(b),
                    self.expr(n)
                )
            }
            Expr::NearChase(p, _) => {
                let tp = self.type_of(p);
                let t = self.type_of(e);
                let k = tp.ptr_depth - t.ptr_depth;
                let p = self.expr(p);
                if k == 0 {
                    p
                } else if t.ptr_depth > 0 {
                    format!(
                        "(({})near_chase((void*){p}, {k}, 0))",
                        c_type(t.base, t.ptr_depth)
                    )
                } else {
                    // full depth: near_chase returns void*, so do the last hop as a deref
                    format!(
                        "(*({})near_chase((void*){p}, {}, 0))",
                        c_type(t.base, 1),
                        k - 1
                    )
                }
            }
            Expr::ArrayLit(_) => {
                panic!(
                    "array literals are only allowed in declarations: int a[3] = {{...}}; in {e:?}"
                )
            }
            // handled directly by stmt (x = Input(); x = near_add(a, b);)
            Expr::Input | Expr::NearAdd(..) | Expr::NearMul(..) => {
                panic!("must be assigned directly to a variable: {e:?}")
            }
        }
    }


    fn assign(&self, lhs: &str, lhs_t: VarType, rhs: &Expr) -> String {
        match rhs {
            // scanf's result must be checked: _FORTIFY_SOURCE + -Werror rejects ignoring it
            Expr::Input => {
                if lhs_t.ptr_depth != 0 || lhs_t.array != ArrayKind::NotArray {
                    panic!("Input() needs a scalar destination, {lhs} is {lhs_t:?}");
                }
                match lhs_t.base {
                    Type::Int => format!("if (scanf(\"%d\", &{lhs}) != 1) exit(1);"),
                    Type::Float => format!("if (scanf(\"%f\", &{lhs}) != 1) exit(1);"),
                    Type::Char => format!("if (scanf(\" %c\", &{lhs}) != 1) exit(1);"),
                    Type::Bool => format!(
                        "{{ int _in; if (scanf(\"%d\", &_in) != 1) exit(1); {lhs} = _in != 0; }}"
                    ),
                }
            }
            // dst = near_add(a, b, n);  ->  near_add_f(dst, a, b, n);
            Expr::NearAdd(a, b, n) => {
                let (ta, tb, tn) = (self.type_of(a), self.type_of(b), self.type_of(n));
                if !(is_vec(&lhs_t) && is_vec(&ta) && is_vec(&tb)) {
                    panic!("near_add needs arrays/pointers, got {lhs} = {lhs_t:?}, {ta:?}, {tb:?}");
                }
                if !(lhs_t.base == ta.base
                    && ta.base == tb.base
                    && matches!(ta.base, Type::Int | Type::Float))
                {
                    panic!("near_add needs matching int or float operands, got {lhs_t:?}, {ta:?}, {tb:?}");
                }
                if !is_int_scalar(&tn) {
                    panic!("near_add length must be an int, got {tn:?}");
                }
                format!(
                    "near_add_{}({lhs}, {}, {}, {});",
                    self.suffix(a),
                    self.expr(a),
                    self.expr(b),
                    self.expr(n)
                )
            }
            Expr::NearMul(a, b, n) => {
                let (ta, tb, tn) = (self.type_of(a), self.type_of(b), self.type_of(n));
                if !(is_vec(&lhs_t) && is_vec(&ta)) {
                    panic!("near_mul needs array/pointer dst and first operand, got {lhs} = {lhs_t:?}, {ta:?}");
                }
                if !(lhs_t.base == ta.base && matches!(ta.base, Type::Int | Type::Float)) {
                    panic!("near_mul needs matching int or float dst and operand, got {lhs_t:?}, {ta:?}");
                }
                if !is_int_scalar(&tn) {
                    panic!("near_mul length must be an int, got {tn:?}");
                }
                let func = if is_vec(&tb) {
                    if tb.base != ta.base {
                        panic!("near_mul operands must match, got {ta:?} and {tb:?}");
                    }
                    "near_mul"
                } else {
                    let is_scalar = tb.ptr_depth == 0 && tb.array == ArrayKind::NotArray;
                    // int scalar into a float array is fine (C converts); float into int would truncate
                    let ok = is_scalar
                        && (tb.base == ta.base || (ta.base == Type::Float && tb.base == Type::Int));
                    if !ok {
                        panic!("near_mul second operand must be an array or matching scalar, got {tb:?} for {ta:?}");
                    }
                    "near_muls"
                };
                format!(
                    "{func}_{}({lhs}, {}, {}, {});",
                    self.suffix(a),
                    self.expr(a),
                    self.expr(b),
                    self.expr(n)
                )
            }
            // x = near_chase(p, n) with variable n: x supplies the result type.
            // A literal n falls through to the default arm (expr handles it).
            Expr::NearChase(p, n) if !matches!(**n, Expr::Number(_)) => {
                let (tp, tn) = (self.type_of(p), self.type_of(n));
                if tp.array != ArrayKind::NotArray || tp.ptr_depth == 0 {
                    panic!("near_chase needs a pointer, got {tp:?}");
                }
                if lhs_t.array != ArrayKind::NotArray
                    || lhs_t.base != tp.base
                    || lhs_t.ptr_depth > tp.ptr_depth
                {
                    panic!("near_chase result {lhs} = {lhs_t:?} doesn't fit pointer {tp:?}");
                }
                if !is_int_scalar(&tn) {
                    panic!("near_chase depth must be an int, got {tn:?}");
                }
                let (p, n) = (self.expr(p), self.expr(n));
                if lhs_t.ptr_depth > 0 {
                    let t = c_type(lhs_t.base, lhs_t.ptr_depth);
                    format!("{lhs} = ({t})near_chase((void*){p}, {n}, 0);")
                } else {
                    // full depth: near_chase returns void*, so do the last hop as a deref
                    let t = c_type(lhs_t.base, 1);
                    format!("{lhs} = *({t})near_chase((void*){p}, ({n}) - 1, 0);")
                }
            }
            _ => format!("{lhs} = {};", self.expr(rhs)),
        }
    }

    // Generates a { ... } body in its own scope; frees the scope's PIM arrays at the end.
    // Returns the lines (each ending in \n) without the surrounding braces.
    fn block(&mut self, stmts: &[Stmt], indent: usize) -> String {
        self.scopes.push(HashMap::new());
        let mut out = String::new();
        for s in stmts {
            out += &self.stmt(s, indent);
            out += "\n";
        }
        out += &self.pop_scope(indent);
        out
    }

    // Pops the innermost scope and returns pim_free lines for its arrays (sorted for stable output).
    fn pop_scope(&mut self, indent: usize) -> String {
        let pad = "    ".repeat(indent);
        let scope = self.scopes.pop().expect("no scope to pop");
        let mut arrays: Vec<&String> = scope
            .iter()
            .filter(|(_, t)| t.array != ArrayKind::NotArray)
            .map(|(name, _)| name)
            .collect();
        arrays.sort();
        arrays.iter().map(|name| format!("{pad}pim_free({name});\n")).collect()
    }

    pub fn stmt(&mut self, s: &Stmt, indent: usize) -> String {
        let pad = "    ".repeat(indent);
        match s {
            Stmt::Decl(t, name, init) => {
                if self.scopes.last().unwrap().contains_key(name) {
                    panic!("{name} already declared in this scope");
                }
                // int a[] = {1, 2, 3};  ->  size comes from the literal
                let mut t = *t;
                if t.array == ArrayKind::Unsized {
                    match init {
                        Some(Expr::ArrayLit(items)) => t.array = ArrayKind::Sized(items.len()),
                        _ => panic!("unsized array {name} needs an array literal initializer"),
                    }
                }

                // build the code before adding name to scope, so `int x = x;` is an error
                let out = match t.array {
                    ArrayKind::NotArray => {
                        let decl = format!("{} {name}", c_type(t.base, t.ptr_depth));
                        match init {
                            // zero-init
                            None => format!("{pad}{decl} = 0;"),
                            Some(Expr::ArrayLit(_)) => panic!("array literal assigned to non-array {name}"),
                            Some(e) if is_special(e) => {
                                format!("{pad}{decl} = 0;\n{pad}{}", self.assign(name, t, e))
                            }
                            Some(e) => format!("{pad}{decl} = {};", self.expr(e)),
                        }
                    }
                    // arrays live in PIM memory:  T* name = pim_alloc(n * sizeof(T));
                    ArrayKind::Sized(n) => {
                        let elem = c_type(t.base, t.ptr_depth);
                        let ptr = c_type(t.base, t.ptr_depth + 1);
                        let mut out = format!(
                            "{pad}{ptr} {name} = pim_alloc({n} * sizeof({elem}));\n\
                             {pad}if (!{name}) exit(1);\n\
                             {pad}memset({name}, 0, {n} * sizeof({elem}));"
                        );
                        match init {
                            None => {}
                            Some(Expr::ArrayLit(items)) => {
                                if items.len() > n {
                                    panic!("{} initializers for {name}[{n}]", items.len());
                                }
                                for (i, x) in items.iter().enumerate() {
                                    out += &format!("\n{pad}{name}[{i}] = {};", self.expr(x));
                                }
                            }
                            Some(e) if is_special(e) => {
                                out += &format!("\n{pad}{}", self.assign(name, t, e));
                            }
                            Some(e) => panic!(
                                "array {name} can only be initialized with {{...}}, near_add or near_mul, got {e:?}"
                            ),
                        }
                        out
                    }
                    ArrayKind::Unsized => unreachable!("resolved above"),
                };
                self.scopes.last_mut().unwrap().insert(name.clone(), t);
                out
            }
            Stmt::Assign(x, e) => {
                let t = *self.lookup(x);
                format!("{pad}{}", self.assign(x, t, e))
            }
            Stmt::IndexAssign(a, i, e) => {
                let target = Expr::Index(Box::new(a.clone()), Box::new(i.clone()));
                format!("{pad}{}", self.assign(&self.expr(&target), self.type_of(&target), e))
            }
            Stmt::DerefAssign(p, e) => {
                let target = Expr::Deref(Box::new(p.clone()));
                format!("{pad}{}", self.assign(&self.expr(&target), self.type_of(&target), e))
            }
            Stmt::If(c, t, f) => {
                let tc = self.type_of(c);
                if tc.ptr_depth != 0 || tc.array != ArrayKind::NotArray {
                    panic!("if condition must be a scalar, got {tc:?} in {c:?}");
                }
                let mut out = format!("{pad}if ({}) {{\n{}{pad}}}", self.expr(c), self.block(t, indent + 1));
                if !f.is_empty() {
                    out += &format!(" else {{\n{}{pad}}}", self.block(f, indent + 1));
                }
                out
            }
            // arrays declared in the body are allocated and freed every iteration
            Stmt::While(c, body) => {
                let tc = self.type_of(c);
                if tc.ptr_depth != 0 || tc.array != ArrayKind::NotArray {
                    panic!("while condition must be a scalar, got {tc:?} in {c:?}");
                }
                format!("{pad}while ({}) {{\n{}{pad}}}", self.expr(c), self.block(body, indent + 1))
            }
            // print(e);  format chosen by type
            Stmt::Output(e) => {
                let t = self.type_of(e);
                let x = self.expr(e);
                if t.array != ArrayKind::NotArray {
                    panic!("print an element, not the whole array: {e:?}");
                }
                if t.ptr_depth > 0 {
                    // cast avoids a -Wformat error
                    return format!("{pad}printf(\"%p\\n\", (void*){x});");
                }
                let fmt = match t.base {
                    Type::Int | Type::Bool => "%d",
                    Type::Float => "%f",
                    Type::Char => "%c",
                };
                format!("{pad}printf(\"{fmt}\\n\", {x});")
            }
            Stmt::ReadGraph { path, offsets, edges, num_verts, num_edges } => {
                format!("{pad}read_graph({path}, {offsets}, {edges}, {num_verts}, {num_edges});")
            }
        }
    }
}

fn c_binop(op: &BinOp) -> &'static str {
    match op {
        BinOp::Add => "+",
        BinOp::Sub => "-",
        BinOp::Mul => "*",
        BinOp::Div => "/",
        BinOp::Mod => "%",
        BinOp::Less => "<",
        BinOp::LessEq => "<=",
        BinOp::Equal => "==",
        BinOp::NotEq => "!=",
        BinOp::Greater => ">",
        BinOp::GreaterEq => ">=",
        BinOp::And => "&&",
        BinOp::Or => "||",
    }
}

fn c_type(base: Type, ptr_depth: usize) -> String {
    let b = match base {
        Type::Int => "int",
        Type::Float => "float",
        Type::Bool => "bool",
        Type::Char => "char",
    };
    format!("{b}{}", "*".repeat(ptr_depth))
}

// one level of array-ness or pointer-ness: float x[N] or float* p
fn is_vec(t: &VarType) -> bool {
    match t.array {
        ArrayKind::NotArray => t.ptr_depth == 1,
        _ => t.ptr_depth == 0,
    }
}

fn is_int_scalar(t: &VarType) -> bool {
    t.base == Type::Int && t.ptr_depth == 0 && t.array == ArrayKind::NotArray
}

// right-hand sides that `assign` turns into a statement instead of `x = expr;`
fn is_special(e: &Expr) -> bool {
    match e {
        Expr::Input | Expr::NearAdd(..) | Expr::NearMul(..) => true,
        Expr::NearChase(_, n) => !matches!(**n, Expr::Number(_)),
        _ => false,
    }
}

pub fn compile(stmts: Vec<Stmt>) -> String {
    let mut c = PIMLangCompiler {
        scopes: vec![HashMap::new()], // top-level scope
    };
    let mut body = String::new();
    for s in &stmts {
        body += &c.stmt(s, 1);
        body += "\n";
    }
    body += &c.pop_scope(1); // pim_free top-level arrays

    format!(
        "#include <stdio.h>
#include <stdlib.h>
#include <stdbool.h>
#include <string.h>
#include <math.h>
#include \"pim_ops.h\"

// CSR format example:
// graph: (0, 1), (0, 2), (1, 2), (2, 0)
// offsets = [0, 2, 3, 4]
// edges = [1, 2, 2, 0]
// to get edges of vertex 1:
// offsets[1] = 2, offsets[2] = 3 -> edges are edges[2] = 2; (1, 2)
// to get edges of vertex 0:
// offsets[0] = 0, offsets[1] = 2 -> edges are edges[0] = 1, edges[1] = 2; (0, 1), (0, 2)
void push(int **arr, int val, int *len, int *cap) {{
    if (*len >= *cap) {{
        *cap *= 2;
        *arr = realloc(*arr, *cap * sizeof(int));
    }}
    (*arr)[(*len)++] = val;
}}

// Merges the two sorted halves [lo, mid) and [mid, hi) into one sorted run.
// dst_verts is moved exactly the same way as src_verts, so each edge's
// source and destination stay at the same index.
void merge(int *src_verts, int *dst_verts, int *tmp_src, int *tmp_dst,
           int lo, int mid, int hi) {{
    int i = lo;  // next edge in the left half
    int j = mid; // next edge in the right half
    int k = lo;  // next free slot in tmp

    // take the smaller source from the front of either half
    while (i < mid && j < hi) {{
        // <= (not <) keeps edges with the same source in their original order
        if (src_verts[i] <= src_verts[j]) {{
            tmp_src[k] = src_verts[i];
            tmp_dst[k] = dst_verts[i];
            i++;
        }} else {{
            tmp_src[k] = src_verts[j];
            tmp_dst[k] = dst_verts[j];
            j++;
        }}
        k++;
    }}

    // one half ran out; copy what's left of the other
    while (i < mid) {{
        tmp_src[k] = src_verts[i];
        tmp_dst[k] = dst_verts[i];
        i++;
        k++;
    }}
    while (j < hi) {{
        tmp_src[k] = src_verts[j];
        tmp_dst[k] = dst_verts[j];
        j++;
        k++;
    }}

    // copy the merged run back into the real arrays
    for (k = lo; k < hi; k++) {{
        src_verts[k] = tmp_src[k];
        dst_verts[k] = tmp_dst[k];
    }}
}}

// Sorts the edges in [lo, hi) by source vertex.
void merge_sort(int *src_verts, int *dst_verts, int *tmp_src, int *tmp_dst,
                int lo, int hi) {{
    if (hi - lo < 2) {{
        return; // 0 or 1 edges are already sorted
    }}
    int mid = lo + (hi - lo) / 2;
    merge_sort(src_verts, dst_verts, tmp_src, tmp_dst, lo, mid);
    merge_sort(src_verts, dst_verts, tmp_src, tmp_dst, mid, hi);
    merge(src_verts, dst_verts, tmp_src, tmp_dst, lo, mid, hi);
}}

// Sorts edges by source vertex in increasing order, keeping each
// dst_verts[i] paired with its src_verts[i].
void sort(int *src_verts, int *dst_verts, int len) {{
    if (len < 2) {{
        return;
    }}
    // scratch space for merging, allocated once for the whole sort
    int *tmp_src = (int *)malloc(len * sizeof(int));
    int *tmp_dst = (int *)malloc(len * sizeof(int));
    if (tmp_src == NULL || tmp_dst == NULL) {{
        printf(\"Error allocating memory for sort\\n\");
        exit(1);
    }}

    merge_sort(src_verts, dst_verts, tmp_src, tmp_dst, 0, len);

    free(tmp_src);
    free(tmp_dst);
}}

void read_graph(char *path, int **offsets, int **edges, int *num_verts, int *num_edges) {{
    FILE* file = fopen(path, \"r\");
    if (file == NULL) {{ printf(\"Error reading file\\n\"); exit(1); }}

    int *src_verts = (int *)malloc(4096 * sizeof(int));
    int *dst_verts = (int *)malloc(4096 * sizeof(int));
    int src_len = 0;
    int src_cap = 4096;
    int dst_len = 0;
    int dst_cap = 4096;

    int v1;
    int v2;

    while (fscanf(file, \"%d %d\", &v1, &v2) == 2) {{
        push(&src_verts, v1, &src_len, &src_cap);
        push(&dst_verts, v2, &dst_len, &dst_cap);
        // printf(\"vert len: %d\\n\", vert_len);
    }}
    fclose(file);
    sort(src_verts, dst_verts, src_len);

    int max_vert = 0;
    for (int i = 0; i < src_len; i++) {{
        if (src_verts[i] > max_vert) {{
            max_vert = src_verts[i];
        }}
        if (dst_verts[i] > max_vert) {{
            max_vert = dst_verts[i];
        }}
    }}
    // for (int i = 0; i < src_len; i++) {{
    //     printf(\"%d %d\\n\", src_verts[i], dst_verts[i]);
    // }}
    // fill in offsets and edges
    *edges = dst_verts;
    *offsets = (int *)malloc((max_vert + 2) * sizeof(int));
    int i = 0;

    for (int v = 0; v <= max_vert + 1; v++) {{
        while (i < src_len && src_verts[i] < v) {{
            i++;
        }}
        (*offsets)[v] = i;
    }}
    *num_verts = max_vert + 1;
    *num_edges = src_len;
    free(src_verts);
    
}}



int main(void) {{
    pim_init();

{body}
    return 0;
}}
"
    )
}
