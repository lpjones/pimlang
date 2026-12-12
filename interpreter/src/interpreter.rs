// use self::Expr::{BoolLiteral, FloatLiteral, IntLiteral};
// use self::PimLang::SetVar;

use pimlang_parser::ast::{ArrayKind, BinOp, Expr, Stmt, Type, UnOp, VarType};

// can't implement Copy
#[derive(Clone, Debug, PartialEq, Copy)]

pub enum Value {
    Float(f32),
    Bool(bool),
    Int(isize),
    Ptr(usize),
}

// use std::ops::Add;
// impl Add for Expr {
//     type Output = Self;
//     fn add (self, rhs: Expr) -> Expr {

//     }
// }

use std::collections::HashMap;
use std::io::BufRead;

// use crate::interpreter::{self, Expr::{BoolLiteral, FloatLiteral,IntLiteral}, PimLang::SetVar};

pub struct VariableStore {
    env: HashMap<String, (usize, VarType)>, // name -> (address, declared type)
    mem: Vec<Value>,               // Actually values
    input: Box<dyn BufRead>,       // Where Input reads from (stdin by default)
}
// pub struct VariableStore(HashMap<Variable, Value>);

// Parses one line of Input: true/false, then an int, then a float
fn parse_input(s: &str) -> Value {
    match s {
        "true" => Value::Bool(true),
        "false" => Value::Bool(false),
        _ => {
            if let Ok(i) = s.parse::<isize>() {
                Value::Int(i)
            } else if let Ok(f) = s.parse::<f32>() {
                Value::Float(f)
            } else {
                panic!("Input: can't parse {:?} as a number or bool", s)
            }
        }
    }
}

fn add(lhs: Value, rhs:Value) -> Value {
    // pointer arithmetic: p + i is the address i slots after p
    if let Value::Ptr(p) = lhs && let Value::Int(i) = rhs {
        return Value::Ptr((p as isize + i) as usize);
    }
    if let Value::Float(a) = lhs {
        if let Value::Float(b) = rhs {
            Value::Float(a + b)
        } else if let Value::Int(b) = rhs {
            Value::Float(a + (b as f32))
        } else {
            panic!("Tried to add non-number!")
        }
    } else if let Value::Int(a) = lhs {
        if let Value::Float(b) = rhs {
            Value::Float((a as f32) + b)
        } else if let Value::Int(b) = rhs {
            Value::Int(a + b)
        } else {
            panic!("Tried to add non-number!")
        }
    } else {
        panic!("Tried to add non-number!")
    }
}

fn sub(lhs: Value, rhs:Value) -> Value {
    if let Value::Float(a) = lhs {
        if let Value::Float(b) = rhs {
            Value::Float(a - b)
        } else if let Value::Int(b) = rhs {
            Value::Float(a - (b as f32))
        } else {
            panic!("Tried to subtract non-number!")
        }
    } else if let Value::Int(a) = lhs {
        if let Value::Float(b) = rhs {
            Value::Float((a as f32) - b)
        } else if let Value::Int(b) = rhs {
            Value::Int(a - b)
        } else {
            panic!("Tried to subtract non-number!")
        }
    } else {
        panic!("Tried to subtract non-number!")
    }
}

fn mul(lhs: Value, rhs: Value) -> Value {
    if let Value::Float(a) = lhs {
        if let Value::Float(b) = rhs {
            Value::Float(a * b)
        } else if let Value::Int(b) = rhs {
            Value::Float(a * (b as f32))
        } else {
            panic!("Tried to multiply non-number!")
        }
    } else if let Value::Int(a) = lhs {
        if let Value::Float(b) = rhs {
            Value::Float((a as f32) * b)
        } else if let Value::Int(b) = rhs {
            Value::Int(a * b)
        } else {
            panic!("Tried to multiply non-number!")
        }
    } else {
        panic!("Tried to multiply non-number!")
    }
}

fn div(lhs: Value, rhs: Value) -> Value {
    if let Value::Float(a) = lhs {
        if let Value::Float(b) = rhs {
            Value::Float(a / b)
        } else if let Value::Int(b) = rhs {
            Value::Float(a / (b as f32))
        } else {
            panic!("Tried to divide non-number!")
        }
    } else if let Value::Int(a) = lhs {
        if let Value::Float(b) = rhs {
            Value::Float((a as f32) / b)
        } else if let Value::Int(b) = rhs {
            Value::Int(a / b)
        } else {
            panic!("Tried to divide non-number!")
        }
    } else {
        panic!("Tried to divide non-number!")
    }
}

fn less(lhs: Value, rhs: Value) -> Value {
    if let Value::Float(a) = lhs {
        if let Value::Float(b) = rhs {
            Value::Bool(a < b)
        } else if let Value::Int(b) = rhs {
            Value::Bool(a < (b as f32))
        }
        // bools get promoted to floats when compared in C
        else if let Value::Bool(b) = rhs {
            Value::Bool(a < b as isize as f32)
        } else {
            panic!("Tried to compare non-number!")
        }
    } else if let Value::Int(a) = lhs {
        if let Value::Float(b) = rhs {
            Value::Bool((a as f32) < b)
        } else if let Value::Int(b) = rhs {
            Value::Bool(a < b)
        } else if let Value::Bool(b) = rhs {
            Value::Bool(a < b as isize)
        } else {
            panic!("Tried to compare non-number!")
        }
    } else {
        panic!("Tried to compare non-number!")
    }
}

fn greater(lhs: Value, rhs:Value) -> Value {
    if let Value::Float(a) = lhs {
        if let Value::Float(b) = rhs {
            Value::Bool(a > b)
        } else if let Value::Int(b) = rhs {
            Value::Bool(a > (b as f32))
        }
        // bools get promoted to floats when compared in C
        else if let Value::Bool(b) = rhs {
            Value::Bool(a > b as isize as f32)
        } else {
            panic!("Tried to compare non-number!")
        }
    } else if let Value::Int(a) = lhs {
        if let Value::Float(b) = rhs {
            Value::Bool((a as f32) > b)
        } else if let Value::Int(b) = rhs {
            Value::Bool(a > b)
        } else if let Value::Bool(b) = rhs {
            Value::Bool(a > b as isize)
        } else {
            panic!("Tried to compare non-number!")
        }
    } else {
        panic!("Tried to compare non-number!")
    }
}

fn equal(lhs: Value, rhs: Value) -> Value {
    match (lhs, rhs) {
        (Value::Ptr(a), Value::Ptr(b)) => return Value::Bool(a == b),
        // p == 0 is a NULL check
        (Value::Ptr(p), Value::Int(i)) | (Value::Int(i), Value::Ptr(p)) => {
            return Value::Bool(p as isize == i);
        }
        _ => {}
    }
    if let Value::Float(a) = lhs {
        if let Value::Float(b) = rhs {
            Value::Bool(a == b)
        } else if let Value::Int(b) = rhs {
            Value::Bool(a == (b as f32))
        } else if let Value::Bool(b) = rhs {
            Value::Bool(a == b as isize as f32)
        } else {
            panic!("Tried to compare non-number!")
        }
    } else if let Value::Int(a) = lhs {
        if let Value::Float(b) = rhs {
            Value::Bool((a as f32) == b)
        } else if let Value::Int(b) = rhs {
            Value::Bool(a == b)
        } else if let Value::Bool(b) = rhs {
            Value::Bool(a == b as isize)
        } else {
            panic!("Tried to compare non-number!")
        }
    } else if let Value::Bool(a) = lhs {
        if let Value::Float(b) = rhs {
            Value::Bool(((a as isize) as f32) == b)
        } else if let Value::Int(b) = rhs {
            Value::Bool((a as isize) == b)
        } else if let Value::Bool(b) = rhs {
            Value::Bool(a == b)
        } else {
            panic!("Tried to compare non-number!")
        }
    } else {
        panic!("Tried to compare non-number!")
    }
}

fn not_equal(lhs:Value, rhs:Value) -> Value {
    if matches!(lhs, Value::Ptr(_)) || matches!(rhs, Value::Ptr(_)) {
        return Value::Bool(!is_true(&equal(lhs, rhs)));
    }
    if let Value::Float(a) = lhs {
        if let Value::Float(b) = rhs {
            Value::Bool(a != b)
        } else if let Value::Int(b) = rhs {
            Value::Bool(a != (b as f32))
        } else if let Value::Bool(b) = rhs {
            Value::Bool(a != b as isize as f32)
        } else {
            panic!("Tried to compare non-number!")
        }
    } else if let Value::Int(a) = lhs {
        if let Value::Float(b) = rhs {
            Value::Bool((a as f32) != b)
        } else if let Value::Int(b) = rhs {
            Value::Bool(a != b)
        } else if let Value::Bool(b) = rhs {
            Value::Bool(a != b as isize)
        } else {
            panic!("Tried to compare non-number!")
        }
    } else if let Value::Bool(a) = lhs {
        if let Value::Float(b) = rhs {
            Value::Bool(((a as isize) as f32) != b)
        } else if let Value::Int(b) = rhs {
            Value::Bool((a as isize) != b)
        } else if let Value::Bool(b) = rhs {
            Value::Bool(a != b)
        } else {
            panic!("Tried to compare non-number!")
        }
    } else {
        panic!("Tried to compare non-number!")
    }
}

fn modulo(lhs: Value, rhs:Value) -> Value {
    if let Value::Int(a) = lhs
        && let Value::Int(b) = rhs
    {
        Value::Int(a % b)
    } else {
        panic!("Tried to modulo a non-int!")
    }
}

fn floor(rhs: Value) -> Value {
    if let Value::Float(a) = rhs {
        Value::Float(a.floor())
    }  else if let Value::Int(a) = rhs {
        Value::Int(a)
    } else {
        panic!("Tried to floor a non-float!")
    }
}

fn ceil(rhs: Value) -> Value {
    if let Value::Float(a) = rhs {
        Value::Float(a.ceil())
    } else if let Value::Int(a) = rhs {
        Value::Int(a)
    } else {
        panic!("Tried to ceil a non-float!")
    }
}

fn abs(rhs: Value) -> Value {
    if let Value::Float(a) = rhs {
        Value::Float(a.abs())
    } else if let Value::Int(a) = rhs {
        Value::Int(a.abs())
    } else {
        panic!("Tried to abs a non-number!")
    }
}

fn is_true(v: &Value) -> bool {
    match v {
            Value::Bool(b) => *b,
            Value::Float(f) => *f != 0.0,
            Value::Int(i) => *i != 0,
            Value::Ptr(p) => *p != 0,
    }
}

fn convert(v: Value, t: VarType) -> Value {
    if t.ptr_depth > 0 || t.array != ArrayKind::NotArray {
        return v;
    }
    match (t.base, v) {
        (Type::Float, Value::Int(i)) => Value::Float(i as f32),
        (Type::Float, Value::Bool(b)) => Value::Float(b as isize as f32),
        (Type::Int | Type::Char, Value::Float(f)) => Value::Int(f as isize),
        (Type::Int | Type::Char, Value::Bool(b)) => Value::Int(b as isize),
        (Type::Bool, v) => Value::Bool(is_true(&v)),
        (_, v) => v,
    }
}

impl VariableStore {
    pub fn new() -> Self {
        Self::with_input(Box::new(std::io::BufReader::new(std::io::stdin())))
    }

    // Reads Input from `input` instead of stdin (e.g. a string in tests)
    pub fn with_input(input: Box<dyn BufRead>) -> Self {
        VariableStore {
            env: HashMap::new(),
            mem: vec![Value::Int(0)], // address 0 is reserved for NULL
            input,
        }
    }

    // Reads one whitespace-separated token, like scanf
    fn read_input(&mut self) -> Value {
        let mut token = String::new();
        loop {
            let buf = self.input.fill_buf().expect("Input: failed to read");
            let Some(&byte) = buf.first() else { break }; // end of input
            self.input.consume(1);
            if !byte.is_ascii_whitespace() {
                token.push(byte as char);
            } else if !token.is_empty() {
                break;
            }
        }
        if token.is_empty() {
            panic!("Input: reached end of input");
        }
        parse_input(&token)
    }

    fn declare(&mut self, t: VarType, name: &str, init: Option<&Expr>) {
        // the type of one element (for a non-array, this is just t)
        let elem = VarType { array: ArrayKind::NotArray, ..t };
        let zero = convert(Value::Int(0), elem);

        let value = match (t.array, init) {
            // int x;
            (ArrayKind::NotArray, None) => zero,
            // int x = e;
            (ArrayKind::NotArray, Some(e)) => {
                let v = self.eval(e);
                convert(v, t)
            }
            // int a[3] = {1, 2, 3};  or  int a[] = {1, 2, 3};
            (kind, Some(Expr::ArrayLit(items))) => {
                let mut vals = Vec::new();
                for e in items {
                    let v = self.eval(e);
                    vals.push(convert(v, elem));
                }
                if let ArrayKind::Sized(n) = kind {
                    if vals.len() > n {
                        panic!("too many values for array {name}[{n}]");
                    }
                    vals.resize(n, zero); // missing values are 0
                }
                let base = self.mem.len();
                self.mem.extend(vals);
                Value::Ptr(base)
            }
            // int a[3];
            (ArrayKind::Sized(n), None) => {
                let base = self.mem.len();
                self.mem.resize(base + n, zero);
                Value::Ptr(base)
            }
            (ArrayKind::Unsized, None) => panic!("array {name}[] needs a size or an initializer"),
            (_, Some(_)) => panic!("array {name} must be initialized with {{...}}"),
        };

        // a declaration inside a loop body reuses its slot on every iteration
        let addr = match self.env.get(name) {
            Some(&(addr, _)) => addr,
            None => {
                self.mem.push(zero);
                self.mem.len() - 1
            }
        };
        self.mem[addr] = value;
        self.env.insert(name.to_string(), (addr, t));
    }


    fn eval(&mut self, e: &Expr) -> Value {
        match e {
            Expr::Number(n) => Value::Int(*n as isize),
            Expr::Float(f) => Value::Float(*f as f32),
            Expr::Bool(b) => Value::Bool(*b),
            Expr::Var(x)    => self.mem[self.addr_of(x)],
            Expr::AddrOf(x) => Value::Ptr(self.addr_of(x)),
            Expr::Deref(p)  => { let a = self.eval_ptr(p); self.mem[a] }
            Expr::Index(a, i) => { let addr = self.index_addr(a, i); self.mem[addr] }
        

        Expr::BinOp(l, BinOp::And, r) => Value::Bool(is_true(&self.eval(l)) && is_true(&self.eval(r))),
        Expr::BinOp(l, BinOp::Or,  r) => Value::Bool(is_true(&self.eval(l)) || is_true(&self.eval(r))),
        Expr::BinOp(l, op, r) => {
            let (l, r) = (self.eval(l), self.eval(r));
            match op {
                BinOp::Add => add(l, r),
                BinOp::Sub => sub(l, r),
                BinOp::Mul => mul(l, r),
                BinOp::Div => div(l, r),
                BinOp::Mod => modulo(l, r),
                BinOp::Less => less(l, r),
                BinOp::Greater => greater(l, r),
                BinOp::Equal => equal(l, r),
                BinOp::NotEq => not_equal(l, r),
                BinOp::LessEq => Value::Bool(is_true(&less(l, r)) || is_true(&equal(l, r))),
                BinOp::GreaterEq => Value::Bool(is_true(&greater(l, r)) || is_true(&equal(l, r))),
                BinOp::And | BinOp::Or => unreachable!(),
            }
        }
        Expr::UnOp(op, x) => {
            let v = self.eval(x);
            match op {
                UnOp::Abs => abs(v),
                UnOp::Floor => floor(v),
                UnOp::Ceil => ceil(v),
                UnOp::Not => Value::Bool(!is_true(&v)),
                UnOp::Neg => sub(Value::Int(0), v),                         
            }
        }
        
        Expr::Input => self.read_input(),   
        Expr::Malloc(n) => {
            let n = match self.eval(n) {
                Value::Int(n) => n,
                Value::Float(f) => f as isize, // malloc(nf): the workloads pass float sizes
                other => panic!("malloc size must be a number, got {other:?}"),
            };
            let base = self.mem.len();
            self.mem.resize(base + n as usize, Value::Int(0));
            Value::Ptr(base)
        }
        Expr::NearDot(a, b, n) => {
            let a = self.eval_ptr(a);
            let b = self.eval_ptr(b);
            let Value::Int(n) = self.eval(n) else { panic!("near_dot length must be an int") };
            let mut acc = Value::Int(0);
            for i in 0..n as usize {
                acc = add(acc, mul(self.mem[a + i], self.mem[b + i]));
            }
            acc
        }
        Expr::NearChase(p, n) => {
            let Value::Int(n) = self.eval(n) else { panic!("near_chase depth must be an int") };
            let mut v = self.eval(p);
            for _ in 0..n {
                let Value::Ptr(a) = v else { panic!("near_chase hit a non-pointer: {v:?}") };
                v = self.mem[a];
            }
            v
        }

        Expr::NearAdd(..) | Expr::NearMul(..) => panic!("near_add/near_mul must be assigned: dst = near_add(a, b, n);"),
        Expr::ArrayLit(_) => panic!("{{...}} can only initialize an array declaration"),
    }
}

fn addr_of(&self, x: &str) -> usize {
    self.env.get(x).unwrap_or_else(|| panic!("undeclared variable {x}")).0
}

fn eval_ptr(&mut self, e: &Expr) -> usize {
    match self.eval(e) { Value::Ptr(a) => a, other => panic!("expected a pointer, got {other:?}") }
}

fn index_addr(&mut self, a: &Expr, i: &Expr) -> usize {   // address of a[i]
    let base = self.eval_ptr(a);
    let Value::Int(i) = self.eval(i) else { panic!("index must be an int") };
    (base as isize + i) as usize
}

pub fn interpret(&mut self, prog: &[Stmt]) {
        for s in prog {
            self.exec(s);
        }
    }

    fn exec(&mut self, s: &Stmt) {
        match s {
            Stmt::Decl(t, name, init) => self.declare(*t, name, init.as_ref()),
            Stmt::Assign(x, e) => { let a = self.addr_of(x); let t = self.env[x].1; self.write(a, Some(t), e) }
            Stmt::IndexAssign(arr, i, e) => { let a = self.index_addr(arr, i); self.write(a, None, e) }
            Stmt::DerefAssign(p, e) => { let a = self.eval_ptr(p); self.write(a, None, e) }
            Stmt::If(c, t, f) => {
                let branch = if is_true(&self.eval(c)) { t } else { f };
                self.interpret(branch);
            }
            Stmt::While(c, body) => {
                while is_true(&self.eval(c)) {
                    self.interpret(body);
                }
            }
            Stmt::Output(e) => {
                match self.eval(e) {
                    Value::Int(a) => println!("{a}"),
                    Value::Float(a) => println!("{a}"),
                    Value::Bool(a) => println!("{a}"),
                    Value::Ptr(a) => println!("{a:#x}"),   // new: pointers can be printed
                }
            }
        }
    }

    /// mem[addr] = rhs   (near_add/near_mul write through the pointer stored at addr)
    fn write(&mut self, addr: usize, ty: Option<VarType>, rhs: &Expr) {
        match rhs {
            Expr::NearAdd(a, b, n) | Expr::NearMul(a, b, n) => {
                let Value::Ptr(dst) = self.mem[addr] else { panic!("near_add/near_mul destination must be an array") };
                let a = self.eval_ptr(a);
                let b = self.eval(b);                  // a pointer (array), or a number (near_mul by a scalar)
                let Value::Int(n) = self.eval(n) else { panic!("length must be an int") };
                for i in 0..n as usize {
                    let x = self.mem[a + i];
                    self.mem[dst + i] = match (rhs, b) {
                        (Expr::NearAdd(..), Value::Ptr(b)) => add(x, self.mem[b + i]),
                        (Expr::NearAdd(..), _) => panic!("near_add needs two arrays"),
                        (_, Value::Ptr(b)) => mul(x, self.mem[b + i]),
                        (_, scalar) => mul(x, scalar),
                    };
                }
            }
            _ => {
                let v = self.eval(rhs);
                self.mem[addr] = match ty {
                    Some(t) => convert(v, t),
                    None => v,
                };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Parses and runs a program, with `input` as its stdin
    fn run(src: &str, input: &'static str) -> VariableStore {
        let prog = pimlang_parser::grammar::ProgramParser::new()
            .parse(src)
            .unwrap_or_else(|e| panic!("{e}"));
        let mut vars = VariableStore::with_input(Box::new(input.as_bytes()));
        vars.interpret(&prog);
        vars
    }

    fn get(vars: &VariableStore, name: &str) -> Value {
        vars.mem[vars.addr_of(name)]
    }

    #[test]
    fn test_near_chase() {
        let v = run("int x = 5; int *p = &x; int **q = &p; int y = near_chase(q, 2);", "");
        assert_eq!(get(&v, "y"), Value::Int(5));
    }
}

// #[test]
// fn test_basic() {
//     //
//     let mut interpreter = VariableStore::new();

//     // a = 2
//     // b = 3 + 0.14
//     // c = a + b
//     // print(c)
//     // while (a) {
//     //   print(a)
//     // }
//     let prog = PimLang::Sequence(
//         Box::new(PimLang::Sequence(
//             Box::new(PimLang::SetVar(
//                 Variable("a".to_string()),
//                 Expr::Literal(Value::Int(2)), // Expr::Ceiling(Box::new(Expr::FloatLiteral(4.5))),
//             )),
//             Box::new(PimLang::SetVar(
//                 Variable("b".to_string()),
//                 Expr::Add(
//                     Box::new(Expr::Literal(Value::Int(3))),
//                     Box::new(Expr::Literal(Value::Float(0.14))),
//                 ),
//             )),
//         )),
//         Box::new(PimLang::SetVar(
//             Variable("c".to_string()),
//             Expr::Add(
//                 Box::new(Expr::Var(Variable("a".to_string()))),
//                 Box::new(Expr::Var(Variable("b".to_string()))),
//             ),
//         )),
//     );
//     interpreter.interpret(&prog);
//     let a = &interpreter.mem[interpreter.env[&Variable("a".to_string())]];
//     let b = &interpreter.mem[interpreter.env[&Variable("b".to_string())]];
//     let c = &interpreter.mem[interpreter.env[&Variable("c".to_string())]];
//     assert_eq!(*a, Value::Int(2));
//     assert_eq!(*b, Value::Float(3.0 + 0.14));
//     assert_eq!(*c, Value::Float(2.0 + (3.0 + 0.14)));
//     // let prog2 = interpreter.interpret(&prog);
// }

// #[test]
// fn test_while() {
//     // a = 10
//     // b = 5
//     // while (a < 20) {
//     // a = a + 1
//     // b = b + 0.5
//     // }
//     let prog = PimLang::Sequence(
//         Box::new(PimLang::SetVar(
//             Variable("a".to_string()),
//             Expr::Literal(Value::Int(10)),
//         )),
//         Box::new(PimLang::Sequence(
//             Box::new(PimLang::SetVar(
//                 Variable("b".to_string()),
//                 Expr::Literal(Value::Int(5)),
//             )),
//             Box::new(PimLang::Sequence(
//                 Box::new(PimLang::While(
//                     Expr::Less(
//                         Box::new(Expr::Var(Variable("a".to_string()))),
//                         Box::new(Expr::Literal(Value::Int(20))),
//                     ),
//                     Box::new(PimLang::SetVar(
//                         Variable("a".to_string()),
//                         Expr::Add(
//                             Box::new(Expr::Var(Variable("a".to_string()))),
//                             Box::new(Expr::Literal(Value::Int(1))),
//                         ),
//                     )),
//                 )),
//                 Box::new(PimLang::Output(Variable("a".to_string()))),
//             )),
//         )),
//     );
//     let mut interpreter = VariableStore::new();
//     interpreter.interpret(&prog);
//     let a = &interpreter.mem[interpreter.env[&Variable("a".to_string())]];
//     let b = &interpreter.mem[interpreter.env[&Variable("b".to_string())]];

//     assert_eq!(*a, Value::Int(20));
//     assert_eq!(*b, Value::Int(5));
// }

// #[test]
// fn test_for() {
//     // sum = 0
//     // i = 0
//     // for (; i < 5; i = i + 1) {
//     // sum = sum + i
//     // }
//     let prog = PimLang::Sequence(
//         Box::new(PimLang::SetVar(
//             Variable("sum".to_string()),
//             Expr::Literal(Value::Int(0)),
//         )),
//         Box::new(PimLang::Sequence(
//             Box::new(PimLang::SetVar(
//                 Variable("i".to_string()),
//                 Expr::Literal(Value::Int(0)),
//             )),
//             Box::new(PimLang::For(
//                 Expr::Less(
//                     Box::new(Expr::Var(Variable("i".to_string()))),
//                     Box::new(Expr::Literal(Value::Int(5))),
//                 ),
//                 Box::new(PimLang::SetVar(
//                     Variable("i".to_string()),
//                     Expr::Add(
//                         Box::new(Expr::Var(Variable("i".to_string()))),
//                         Box::new(Expr::Literal(Value::Int(1))),
//                     ),
//                 )),
//                 Box::new(PimLang::SetVar(
//                     Variable("sum".to_string()),
//                     Expr::Add(
//                         Box::new(Expr::Var(Variable("sum".to_string()))),
//                         Box::new(Expr::Var(Variable("i".to_string()))),
//                     ),
//                 )),
//             )),
//         )),
//     );
//     let mut interpreter = VariableStore::new();
//     interpreter.interpret(&prog);
//     let sum = &interpreter.mem[interpreter.env[&Variable("sum".to_string())]];
//     let i = &interpreter.mem[interpreter.env[&Variable("i".to_string())]];

//     // body runs for i = 0..4, so sum = 0 + 1 + 2 + 3 + 4
//     assert_eq!(*sum, Value::Int(10));
//     assert_eq!(*i, Value::Int(5));
// }

// #[test]
// fn test_expr() {
//     let mut interpreter = VariableStore::new();
//     // a = (10.3 + 32) + ((5 % 2) * 2.4)
//     let prog = PimLang::SetVar(
//         Variable("a".to_string()),
//         Expr::Add(
//             Box::new(Expr::Add(
//                 Box::new(Expr::Literal(Value::Float(10.3))),
//                 Box::new(Expr::Literal(Value::Int(34))),
//             )),
//             Box::new(Expr::Multiply(
//                 Box::new(Expr::Modulo(
//                     Box::new(Expr::Literal(Value::Int(5))),
//                     Box::new(Expr::Literal(Value::Int(2))),
//                 )),
//                 Box::new(Expr::Literal(Value::Float(2.4))),
//             )),
//         ),
//     );
//     interpreter.interpret(&prog);
//     let a = &interpreter.mem[interpreter.env[&Variable("a".to_string())]];

//     assert_eq!(*a, Value::Float((10.3 + 34.0) + ((5 % 2) as f32 * 2.4)))
// }

// // Builds Sequence(s1, Sequence(s2, ...)) from a list of statements.
// #[cfg(test)]
// fn seq(stmts: Vec<PimLang>) -> PimLang {
//     stmts
//         .into_iter()
//         .rev()
//         .reduce(|rest, s| PimLang::Sequence(Box::new(s), Box::new(rest)))
//         .expect("seq needs at least one statement")
// }

// #[test]
// fn test_ptr_deref() {
//     // x = 1
//     // p = &x
//     // pp = &p
//     // x = 2
//     // y = *p
//     // z = **pp
//     let v = |s: &str| Variable(s.to_string());
//     let prog = seq(vec![
//         PimLang::SetVar(v("x"), Expr::Literal(Value::Int(1))),
//         PimLang::SetVar(v("p"), Expr::Addr(v("x"))),
//         PimLang::SetVar(v("pp"), Expr::Addr(v("p"))),
//         PimLang::SetVar(v("x"), Expr::Literal(Value::Int(2))),
//         PimLang::SetVar(v("y"), Expr::Deref(Box::new(Expr::Var(v("p"))))),
//         PimLang::SetVar(
//             v("z"),
//             Expr::Deref(Box::new(Expr::Deref(Box::new(Expr::Var(v("pp")))))),
//         ),
//     ]);
//     let mut interpreter = VariableStore::new();
//     interpreter.interpret(&prog);
//     let get = |name: &str| interpreter.mem[interpreter.env[&v(name)]];

//     // p holds x's address, and pp holds p's address
//     assert_eq!(get("p"), Value::Ptr(interpreter.env[&v("x")]));
//     assert_eq!(get("pp"), Value::Ptr(interpreter.env[&v("p")]));
//     // reassigning x after taking its address is visible through p and pp
//     assert_eq!(get("y"), Value::Int(2));
//     assert_eq!(get("z"), Value::Int(2));
// }

// #[test]
// fn test_ptr_store() {
//     // x = 1
//     // p = &x
//     // pp = &p
//     // *p = 5
//     // **pp = *p + 1
//     let v = |s: &str| Variable(s.to_string());
//     let prog = seq(vec![
//         PimLang::SetVar(v("x"), Expr::Literal(Value::Int(1))),
//         PimLang::SetVar(v("p"), Expr::Addr(v("x"))),
//         PimLang::SetVar(v("pp"), Expr::Addr(v("p"))),
//         PimLang::Store(Expr::Var(v("p")), Expr::Literal(Value::Int(5))),
//         PimLang::Store(
//             Expr::Deref(Box::new(Expr::Var(v("pp")))),
//             Expr::Add(
//                 Box::new(Expr::Deref(Box::new(Expr::Var(v("p"))))),
//                 Box::new(Expr::Literal(Value::Int(1))),
//             ),
//         ),
//     ]);
//     let mut interpreter = VariableStore::new();
//     interpreter.interpret(&prog);
//     let get = |name: &str| interpreter.mem[interpreter.env[&v(name)]];

//     // both writes landed in x, and the pointers themselves are unchanged
//     assert_eq!(get("x"), Value::Int(6));
//     assert_eq!(get("p"), Value::Ptr(interpreter.env[&v("x")]));
// }

// #[test]
// fn test_near_chase() {
//     // x = 42
//     // p1 = &x
//     // p2 = &p1
//     // p3 = &p2
//     // r0 = near_chase(p3, 0)   // p3
//     // r1 = near_chase(p3, 1)   // *p3
//     // r2 = near_chase(p3, 2)   // **p3
//     // r3 = near_chase(p3, 3)   // ***p3
//     let v = |s: &str| Variable(s.to_string());
//     let chase = |dst: &str, n: isize| {
//         PimLang::NearChase(v(dst), Expr::Var(v("p3")), Expr::Literal(Value::Int(n)))
//     };
//     let prog = seq(vec![
//         PimLang::SetVar(v("x"), Expr::Literal(Value::Int(42))),
//         PimLang::SetVar(v("p1"), Expr::Addr(v("x"))),
//         PimLang::SetVar(v("p2"), Expr::Addr(v("p1"))),
//         PimLang::SetVar(v("p3"), Expr::Addr(v("p2"))),
//         chase("r0", 0),
//         chase("r1", 1),
//         chase("r2", 2),
//         chase("r3", 3),
//     ]);
//     let mut interpreter = VariableStore::new();
//     interpreter.interpret(&prog);
//     let get = |name: &str| interpreter.mem[interpreter.env[&v(name)]];
//     let addr = |name: &str| Value::Ptr(interpreter.env[&v(name)]);

//     // each extra step follows one more level of the chain
//     assert_eq!(get("r0"), addr("p2"));
//     assert_eq!(get("r1"), addr("p1"));
//     assert_eq!(get("r2"), addr("x"));
//     assert_eq!(get("r3"), Value::Int(42));
//     // chasing reads through p3 without changing it
//     assert_eq!(get("p3"), addr("p2"));
// }

// #[test]
// fn test_near_dot() {
//     // a = alloc(3)
//     // b = alloc(3)
//     // a[0..3] = {1, 2, 3}
//     // b[0..3] = {4, 5.5, 6}
//     // d = near_dot(a, b, 3)    // 1*4 + 2*5.5 + 3*6 = 33.0
//     // a1 = a[1]                // *(a + 1)
//     let v = |s: &str| Variable(s.to_string());
//     let int = |n: isize| Expr::Literal(Value::Int(n));
//     // a[i] = val   is   Store(a + i, val)
//     let set = |arr: &str, i: isize, val: Expr| {
//         PimLang::Store(
//             Expr::Add(Box::new(Expr::Var(v(arr))), Box::new(int(i))),
//             val,
//         )
//     };
//     let prog = seq(vec![
//         PimLang::Alloc(v("a"), int(3)),
//         PimLang::Alloc(v("b"), int(3)),
//         set("a", 0, int(1)),
//         set("a", 1, int(2)),
//         set("a", 2, int(3)),
//         set("b", 0, int(4)),
//         set("b", 1, Expr::Literal(Value::Float(5.5))),
//         set("b", 2, int(6)),
//         PimLang::NearDot(v("d"), Expr::Var(v("a")), Expr::Var(v("b")), int(3)),
//         PimLang::SetVar(
//             v("a1"),
//             Expr::Deref(Box::new(Expr::Add(
//                 Box::new(Expr::Var(v("a"))),
//                 Box::new(int(1)),
//             ))),
//         ),
//     ]);
//     let mut interpreter = VariableStore::new();
//     interpreter.interpret(&prog);
//     let get = |name: &str| interpreter.mem[interpreter.env[&v(name)]];

//     assert_eq!(get("d"), Value::Float(33.0));
//     assert_eq!(get("a1"), Value::Int(2));
// }

// #[test]
// fn test_input() {
//     // x = 0
//     // p = &x
//     // input(a)        // 5
//     // input(b)        // 2.5
//     // input(c)        // true
//     // input(x)        // "  -7  "
//     // s = a + b
//     // y = *p
//     let v = |s: &str| Variable(s.to_string());
//     let prog = seq(vec![
//         PimLang::SetVar(v("x"), Expr::Literal(Value::Int(0))),
//         PimLang::SetVar(v("p"), Expr::Addr(v("x"))),
//         PimLang::Input(v("a")),
//         PimLang::Input(v("b")),
//         PimLang::Input(v("c")),
//         PimLang::Input(v("x")),
//         PimLang::SetVar(
//             v("s"),
//             Expr::Add(Box::new(Expr::Var(v("a"))), Box::new(Expr::Var(v("b")))),
//         ),
//         PimLang::SetVar(v("y"), Expr::Deref(Box::new(Expr::Var(v("p"))))),
//     ]);
//     let input = "5\n2.5\ntrue\n  -7  \n";
//     let mut interpreter = VariableStore::with_input(Box::new(input.as_bytes()));
//     interpreter.interpret(&prog);
//     let get = |name: &str| interpreter.mem[interpreter.env[&v(name)]];

//     assert_eq!(get("a"), Value::Int(5));
//     assert_eq!(get("b"), Value::Float(2.5));
//     assert_eq!(get("c"), Value::Bool(true));
//     assert_eq!(get("s"), Value::Float(7.5));
//     // input into x landed in x's existing slot, so p still sees it
//     assert_eq!(get("y"), Value::Int(-7));
// }

// #[test]
// fn test_logic() {
//     let v = |s: &str| Variable(s.to_string());
//     let lit = |x: Value| Box::new(Expr::Literal(x));
//     let var = |s: &str| Box::new(Expr::Var(v(s)));
//     let (t, f) = (Value::Bool(true), Value::Bool(false));

//     // count = 3
//     // max_iter = 10
//     // diff = 0.5
//     // e = 0.01
//     // go = count < max_iter && diff > e
//     // stop = !(count < max_iter) || !(diff > e)
//     let prog = seq(vec![
//         PimLang::SetVar(v("count"), Expr::Literal(Value::Int(3))),
//         PimLang::SetVar(v("max_iter"), Expr::Literal(Value::Int(10))),
//         PimLang::SetVar(v("diff"), Expr::Literal(Value::Float(0.5))),
//         PimLang::SetVar(v("e"), Expr::Literal(Value::Float(0.01))),
//         PimLang::SetVar(
//             v("go"),
//             Expr::And(
//                 Box::new(Expr::Less(var("count"), var("max_iter"))),
//                 Box::new(Expr::Greater(var("diff"), var("e"))),
//             ),
//         ),
//         PimLang::SetVar(
//             v("stop"),
//             Expr::Or(
//                 Box::new(Expr::Not(Box::new(Expr::Less(
//                     var("count"),
//                     var("max_iter"),
//                 )))),
//                 Box::new(Expr::Not(Box::new(Expr::Greater(var("diff"), var("e"))))),
//             ),
//         ),
//     ]);
//     let mut interpreter = VariableStore::new();
//     interpreter.interpret(&prog);
//     let get = |name: &str| interpreter.mem[interpreter.env[&v(name)]];
//     let eval = |e: Expr| e.evaluate_expr(&interpreter);

//     assert_eq!(get("go"), t);
//     assert_eq!(get("stop"), f);

//     // full truth tables
//     for (a, b) in [(false, false), (false, true), (true, false), (true, true)] {
//         let (va, vb) = (Value::Bool(a), Value::Bool(b));
//         assert_eq!(eval(Expr::And(lit(va), lit(vb))), Value::Bool(a && b));
//         assert_eq!(eval(Expr::Or(lit(va), lit(vb))), Value::Bool(a || b));
//     }
//     assert_eq!(eval(Expr::Not(lit(t))), f);
//     assert_eq!(eval(Expr::Not(lit(f))), t);

//     // ints and floats are true when non-zero, like C, and the result is always a Bool
//     assert_eq!(
//         eval(Expr::And(lit(Value::Int(2)), lit(Value::Float(0.5)))),
//         t
//     );
//     assert_eq!(eval(Expr::And(lit(Value::Int(2)), lit(Value::Int(0)))), f);
//     assert_eq!(
//         eval(Expr::Or(lit(Value::Float(0.0)), lit(Value::Int(-1)))),
//         t
//     );
//     assert_eq!(
//         eval(Expr::Or(lit(Value::Float(0.0)), lit(Value::Int(0)))),
//         f
//     );
//     assert_eq!(eval(Expr::Not(lit(Value::Int(0)))), t);
//     assert_eq!(eval(Expr::Not(lit(Value::Float(3.5)))), f);

//     // short-circuit, like C: once the left side decides the answer the right
//     // side is skipped. "missing" was never set, so evaluating it would panic.
//     assert_eq!(eval(Expr::And(lit(f), var("missing"))), f);
//     assert_eq!(eval(Expr::Or(lit(t), var("missing"))), t);
// }

// // arr[idx]
// #[cfg(test)]
// fn load(arr: &str, idx: Expr) -> Expr {
//     Expr::Deref(Box::new(Expr::Add(
//         Box::new(Expr::Var(Variable(arr.to_string()))),
//         Box::new(idx),
//     )))
// }

// // arr[idx] = val
// #[cfg(test)]
// fn store(arr: &str, idx: Expr, val: Expr) -> PimLang {
//     PimLang::Store(
//         Expr::Add(
//             Box::new(Expr::Var(Variable(arr.to_string()))),
//             Box::new(idx),
//         ),
//         val,
//     )
// }

// // graph vertices
// // graph successors
// #[cfg(test)]
// fn build_graph(n_verts: isize, pairs: &[(isize, isize)]) -> PimLang {
//     let mut offsets: Vec<isize> = Vec::new();
//     let mut edges: Vec<isize> = Vec::new();

//     // vertex 0's successors start at index 0
//     offsets.push(0);

//     for v in 0..n_verts {
//         // add every successor of v to the end of edges
//         for i in 0..pairs.len() {
//             let src = pairs[i].0;
//             let dst = pairs[i].1;
//             if src == v {
//                 edges.push(dst);
//             }
//         }
//         // v's successors end here, so the next vertex's start here
//         offsets.push(edges.len() as isize);
//     }

//     // write PimLang statements that put the graph in memory
//     let mut prog: Vec<PimLang> = Vec::new();

//     // N = n_verts
//     prog.push(PimLang::SetVar(
//         Variable("N".to_string()),
//         Expr::Literal(Value::Int(n_verts)),
//     ));

//     // pagerank = alloc(N)
//     // next_pagerank = alloc(N)
//     // (the PageRank program fills in their values)
//     prog.push(PimLang::Alloc(
//         Variable("pagerank".to_string()),
//         Expr::Literal(Value::Int(n_verts)),
//     ));
//     prog.push(PimLang::Alloc(
//         Variable("next_pagerank".to_string()),
//         Expr::Literal(Value::Int(n_verts)),
//     ));

//     // offsets = alloc(N + 1)
//     // offsets[i] = ...
//     prog.push(PimLang::Alloc(
//         Variable("offsets".to_string()),
//         Expr::Literal(Value::Int(offsets.len() as isize)),
//     ));
//     for i in 0..offsets.len() {
//         prog.push(store(
//             "offsets",
//             Expr::Literal(Value::Int(i as isize)),
//             Expr::Literal(Value::Int(offsets[i])),
//         ));
//     }

//     // edges = alloc(number of edges)
//     // edges[i] = ...
//     prog.push(PimLang::Alloc(
//         Variable("edges".to_string()),
//         Expr::Literal(Value::Int(edges.len() as isize)),
//     ));
//     for i in 0..edges.len() {
//         prog.push(store(
//             "edges",
//             Expr::Literal(Value::Int(i as isize)),
//             Expr::Literal(Value::Int(edges[i])),
//         ));
//     }

//     seq(prog)
// }

// // 1 parallel_for (v: graph.vertices) {
// // 2 v.pagerank = 1.0 / graph.num_vertices;
// // 3 v.next_pagerank = 0.15 / graph.num_vertices;
// // 4 }
// // 5 count = 0;
// // 6 do {
// // 7 parallel_for (v: graph.vertices) {
// // 8 delta = 0.85 * v.pagerank / v.out_degree;
// // 9 for (w: v.successors) {
// // 10 atomic w.next_pagerank += delta;
// // 11 }
// // 12 }
// // 13 diff = 0.0;
// // 14 parallel_for (v: graph.vertices) {
// // 15 atomic diff += abs(v.next_pagerank - v.pagerank);
// // 16 v.pagerank = v.next_pagerank;
// // 17 v.next_pagerank = 0.15 / graph.num_vertices;
// // 18 }
// // 19 } while (++count < max_iteration && diff > e);
// #[test]
// fn test_pagerank() {
//     // N: num verticies
//     // pagerank: size N
//     // next_pagerank: size N
//     // offsets: size N + 1, start of each vertices edges
//     // edges: size E, stores edges
//     let build = build_graph(4, &[(0, 1), (0, 2), (1, 2), (2, 3)]);
//     let mut interpreter = VariableStore::new();

//     // A bunch of helper functions ( we need parser )
//     let var = |s: &str| Variable(s.to_string());
//     let get = |s: &str| Expr::Var(Variable(s.to_string()));
//     let int = |n: isize| Expr::Literal(Value::Int(n));
//     let float = |n: f32| Expr::Literal(Value::Float(n));
//     let add = |a: Expr, b: Expr| Expr::Add(Box::new(a), Box::new(b));
//     let sub = |a: Expr, b: Expr| Expr::Subtract(Box::new(a), Box::new(b));
//     let mul = |a: Expr, b: Expr| Expr::Multiply(Box::new(a), Box::new(b));
//     let div = |a: Expr, b: Expr| Expr::Divide(Box::new(a), Box::new(b));
//     let less = |a: Expr, b: Expr| Expr::Less(Box::new(a), Box::new(b));
//     let greater = |a: Expr, b: Expr| Expr::Greater(Box::new(a), Box::new(b));
//     let and = |a: Expr, b: Expr| Expr::And(Box::new(a), Box::new(b));
//     let abs = |a: Expr| Expr::Abs(Box::new(a));

//     // i = start;
//     // for (; i < end; i++) { body }
//     let for_range = |i: &str, start: Expr, end: Expr, body: PimLang| {
//         seq(vec![
//             PimLang::SetVar(var(i), start),
//             PimLang::For(
//                 less(get(i), end),
//                 Box::new(PimLang::SetVar(var(i), add(get(i), int(1)))),
//                 Box::new(body),
//             ),
//         ])
//     };

//     let prog = seq(vec![
//         build,
//         for_range(
//             // 1
//             "v",
//             int(0),
//             get("N"),
//             seq(vec![
//                 store("pagerank", get("v"), div(float(1.0), get("N"))), // 2
//                 store("next_pagerank", get("v"), div(float(0.15), get("N"))), // 3
//             ]),
//         ),
//         PimLang::SetVar(var("count"), int(0)),           // 5
//         PimLang::SetVar(var("max_iteration"), int(100)), // wasn't defined in sudo code
//         PimLang::SetVar(var("e"), float(0.0001)),        // wasn't defined in sudo code
//         PimLang::SetVar(var("while_expr"), Expr::Literal(Value::Bool(true))), // convert do to while
//         PimLang::While(
//             // 7
//             get("while_expr"),
//             Box::new(seq(vec![for_range(
//                 "v",
//                 int(0),
//                 get("N"),
//                 seq(vec![
//                     PimLang::SetVar(
//                         // 8
//                         var("delta"),
//                         div(
//                             mul(float(0.85), load("pagerank", get("v"))),
//                             sub(
//                                 load("offsets", add(get("v"), int(1))),
//                                 load("offsets", get("v")),
//                             ),
//                         ),
//                     ),
//                     for_range(  // 9
//                         "j",
//                         load("offsets", get("v")),
//                         load("offsets", add(get("v"), int(1))),
//                         seq(vec![
//                             PimLang::SetVar(var("w"), load("edges", get("j"))),
//                             store(  // 10
//                                 "next_pagerank",
//                                 get("w"),
//                                 add(load("next_pagerank", get("w")), get("delta")),
//                             ),
//                         ]),
//                     ),
//                 ]),
//             )])),
//         ),
//     ]);

//     interpreter.interpret(&prog);
// }
