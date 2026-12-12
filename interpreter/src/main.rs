use interpreter::VariableStore;
use pimlang_parser::grammar::ProgramParser;

fn main() {
    let path = std::env::args().nth(1).expect("usage: interpreter <file.pim>");
    let src = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("can't read {path}: {e}"));
    let prog = ProgramParser::new()
        .parse(&src)
        .unwrap_or_else(|e| panic!("parse error: {e}"));
    VariableStore::new().interpret(&prog);
}
