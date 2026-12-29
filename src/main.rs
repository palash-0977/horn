// The Horn compiler: source -> tokens -> tree -> checks -> C -> native program.
use std::{collections::HashMap, env, fs, path::Path, process::Command};

#[derive(Clone, Copy, Default)]
struct Pos { line: usize, col: usize, file: usize }

struct Diag { pos: Pos, msg: String, hint: String }

// ---------------- Lexer ----------------
#[derive(Clone, PartialEq)]
enum Tok { Int(i64), Num(f64), Str(String), Char(u8), Ident(String), Sym(&'static str), Eof }

#[derive(Clone)]
struct Token { tok: Tok, pos: Pos }

const SYMBOLS: [&str; 31] = ["++", "--", "+=", "-=", "->", "==", "!=", "<=", ">=", "&&", "||", "+", "-", "*", "/", "%",
    "<", ">", "=", "!", "(", ")", "{", "}", "[", "]", ",", ":", ";", ".", "$"];

fn lex(src: &str, errs: &mut Vec<Diag>) -> Vec<Token> {
    let c: Vec<char> = src.chars().collect();
    let (mut i, mut line, mut start_of_line) = (0, 1, 0);
    let mut out = vec![];
    while i < c.len() {
        let ch = c[i];
        let pos = Pos { line, col: i - start_of_line + 1, file: 0 };
        let mut err = |msg: &str, hint: &str| errs.push(Diag { pos, msg: msg.into(), hint: hint.into() });
        if ch == '\n' {
            i += 1; line += 1; start_of_line = i;
        } else if ch.is_whitespace() || ch == '\u{feff}' {
            i += 1;
        } else if ch == '#' || (ch == '/' && c.get(i + 1) == Some(&'/')) {
            while i < c.len() && c[i] != '\n' { i += 1; }
        } else if ch == '/' && c.get(i + 1) == Some(&'*') {
            i += 2;
            while i < c.len() && !(c[i] == '*' && c.get(i + 1) == Some(&'/')) {
                if c[i] == '\n' { line += 1; start_of_line = i + 1; }
                i += 1;
            }
            if i >= c.len() { err("this comment is never closed", "add */ where the comment ends"); }
            i += 2;
        } else if "≤≥≠".contains(ch) {
            out.push(Token { tok: Tok::Sym(match ch { '≤' => "<=", '≥' => ">=", _ => "!=" }), pos });
            i += 1;
        } else if ch.is_ascii_digit() {
            let s = i;
            while i < c.len() && c[i].is_ascii_digit() { i += 1; }
            let decimal = c.get(i) == Some(&'.') && c.get(i + 1).is_some_and(|x| x.is_ascii_digit());
            if decimal {
                i += 1;
                while i < c.len() && c[i].is_ascii_digit() { i += 1; }
            }
            let text: String = c[s..i].iter().collect();
            let tok = if decimal { Tok::Num(text.parse().unwrap_or(0.0)) } else {
                Tok::Int(text.parse().unwrap_or_else(|_| { err("this number is too big", "int holds up to 9223372036854775807"); 0 }))
            };
            out.push(Token { tok, pos });
        } else if ch.is_ascii_alphabetic() || ch == '_' {
            let s = i;
            while i < c.len() && (c[i].is_ascii_alphanumeric() || c[i] == '_') { i += 1; }
            out.push(Token { tok: Tok::Ident(c[s..i].iter().collect()), pos });
        } else if "\"“”'‘’".contains(ch) {
            let close = if "\"“”".contains(ch) { "\"“”" } else { "'‘’" };
            let mut text = String::new();
            i += 1;
            while i < c.len() && c[i] != '\n' && !close.contains(c[i]) {
                if c[i] == '\\' && i + 1 < c.len() && c[i + 1] != '\n' {
                    i += 1;
                    text.push(match c[i] {
                        'n' => '\n', 't' => '\t', '\\' => '\\', '"' => '"', '\'' => '\'',
                        _ => { err("unknown escape", "use \\n, \\t, \\\\ or \\\""); '?' }
                    });
                } else if c[i] == '\0' {
                    err("invalid character in text", "remove it");
                } else {
                    text.push(c[i]);
                }
                i += 1;
            }
            if i >= c.len() || c[i] == '\n' { err("missing closing quote", "add a quote at the end of the text"); } else { i += 1; }
            if close.starts_with('\'') {
                if text.len() != 1 { err("a char holds exactly one ASCII character", "use double quotes for text"); }
                out.push(Token { tok: Tok::Char(text.bytes().next().unwrap_or(b'?')), pos });
            } else {
                out.push(Token { tok: Tok::Str(text), pos });
            }
        } else if let Some(s) = SYMBOLS.iter().find(|s| s.chars().enumerate().all(|(k, x)| c.get(i + k) == Some(&x))) {
            i += s.len();
            out.push(Token { tok: Tok::Sym(s), pos });
        } else {
            err(&format!("unexpected character '{ch}'"), "remove it");
            i += 1;
        }
    }
    out.push(Token { tok: Tok::Eof, pos: Pos { line, col: i.saturating_sub(start_of_line) + 1, file: 0 } });
    out
}

// ---------------- Tree ----------------
#[derive(Clone, Copy, PartialEq)]
enum Base { Int, Double, Float, Bool, Str, Char, Any, Table, Struct(usize), Void, Unknown }

#[derive(Clone, Copy, PartialEq)]
struct Ty { base: Base, array: bool, list: bool, dict: bool }

const fn one(base: Base) -> Ty { Ty { base, array: false, list: false, dict: false } }
const UNKNOWN: Ty = one(Base::Unknown);

fn base_of(s: &str) -> Option<Base> {
    Some(match s { "int" => Base::Int, "double" => Base::Double, "float" => Base::Float,
        "bool" => Base::Bool, "string" => Base::Str, "char" => Base::Char, _ => return None })
}

fn show(t: Ty) -> String {
    let n = match t.base { Base::Int => "int", Base::Double => "double", Base::Float => "float", Base::Bool => "bool",
        Base::Str => "string", Base::Char => "char", Base::Any => "any", Base::Table => "table", Base::Struct(_) => "struct", Base::Void => "nothing", Base::Unknown => "unknown" };
    if t.dict { format!("dict<{n}>") } else if t.list { format!("list<{n}>") } else if t.array { format!("{n} array") } else { n.into() }
}

#[derive(Clone)]
struct Expr { pos: Pos, kind: Kind }
#[derive(Clone)]
enum Kind {
    Int(i64), Num(f64), Str(String), Char(u8), Bool(bool), Var(String),
    List(Vec<Expr>), Split(Box<Expr>), Field(Box<Expr>, String), Index(Box<Expr>, Box<Expr>), Unary(&'static str, Box<Expr>),
    Binary(&'static str, Box<Expr>, Box<Expr>), Call(String, Vec<Expr>),
}

#[derive(Clone, Copy, PartialEq)]
enum Mode { Typed, Let, Var, Const }

struct Decl { mode: Mode, ty: Option<Base>, list: bool, array: bool, size: Option<i64>, name: String, value: Option<Expr>, pos: Pos }

enum Stmt {
    Dict(String, Option<Base>, Vec<(Expr, Expr)>, Pos),
    For(Expr, Box<Stmt>, Vec<Stmt>),
    Each(String, Expr, Vec<Stmt>, Pos),
    Loop(Vec<Stmt>),
    Jump(bool, Pos),
    Method(Expr, String, Expr, Option<Expr>, Pos),
    Decl(Decl),
    Assign(Expr, Expr),
    If(Expr, Vec<Stmt>, Vec<Stmt>),
    While(Expr, Vec<Stmt>),
    Return(Option<Expr>, Pos),
    Print(Expr, bool, Vec<Expr>),
    Table(String, Base, Vec<(String, Expr)>, Pos),
    Call(Expr),
}

struct Func { name: String, params: Vec<(String, Ty, Pos, Option<Expr>)>, ret: Ty, body: Vec<Stmt>, pos: Pos }

// ---------------- Parser ----------------
const KEYWORDS: [&str; 30] = ["fn", "let", "var", "const", "if", "else", "while", "return", "print", "println",
    "true", "false", "nextline", "int", "double", "float", "bool", "string", "char", "list", "import", "table", "for", "in", "loop", "break", "continue", "struct", "dict", "design"];

type Res<T> = Result<T, Diag>;

struct Parser { t: Vec<Token>, i: usize, depth: usize, errs: Vec<Diag>, tables: bool,
    structs: Vec<(String, Vec<(String, Base)>)>, designs: Vec<(String, [String; 6])> }

impl Parser {
    fn peek(&self) -> &Tok { &self.t[self.i].tok }
    fn pos(&self) -> Pos { self.t[self.i].pos }
    fn next(&mut self) -> Tok {
        let t = self.peek().clone();
        if t != Tok::Eof { self.i += 1; }
        t
    }
    fn is(&self, s: &str) -> bool {
        match self.peek() { Tok::Sym(x) => *x == s, Tok::Ident(x) => x == s, _ => false }
    }
    fn eat(&mut self, s: &str) -> bool {
        let hit = self.is(s);
        if hit { self.i += 1; }
        hit
    }
    fn fail<T>(&self, pos: Pos, msg: impl Into<String>, hint: impl Into<String>) -> Res<T> {
        Err(Diag { pos, msg: msg.into(), hint: hint.into() })
    }
    fn expect(&mut self, s: &str) -> Res<()> {
        if self.eat(s) { return Ok(()); }
        self.fail(self.pos(), format!("expected '{s}' here"), format!("add '{s}'"))
    }
    fn name(&mut self) -> Res<String> {
        let pos = self.pos();
        match self.next() {
            Tok::Ident(s) if !KEYWORDS.contains(&s.as_str()) => Ok(s),
            Tok::Ident(s) => self.fail(pos, format!("'{s}' is a reserved word"), "choose another name"),
            _ => self.fail(pos, "expected a name", "names start with a letter or _"),
        }
    }
    fn base(&mut self) -> Res<Base> {
        let pos = self.pos();
        match self.next() {
            Tok::Ident(s) if base_of(&s).is_some() => Ok(base_of(&s).unwrap()),
            Tok::Ident(s) if self.structs.iter().any(|x| x.0 == s) => Ok(Base::Struct(self.structs.iter().position(|x| x.0 == s).unwrap())),
            _ => self.fail(pos, "expected a type", "use int, double, float, bool, string or char"),
        }
    }

    fn list_type(&mut self) -> Res<Base> {
        self.expect("<")?;
        let pos = self.pos();
        let b = if self.eat("any") { Base::Any } else {
            match self.base() {
                Ok(b) => b,
                Err(_) => return self.fail(pos, "unknown list type", "use int, double, float, bool, string, char, or any for mixed values"),
            }
        };
        self.expect(">")?;
        Ok(b)
    }

    // After an error, skip to the next line (and past any block opened on the way).
    fn recover(&mut self, line: usize) {
        let mut open = 0;
        while *self.peek() != Tok::Eof {
            if open == 0 && (self.pos().line > line || self.is("}")) { break; }
            if self.is("{") { open += 1; }
            if self.is("}") { open -= 1; }
            self.i += 1;
        }
    }

    fn program(&mut self) -> (Vec<Decl>, Vec<Func>) {
        let (mut consts, mut funcs) = (vec![], vec![]);
        while *self.peek() != Tok::Eof {
            if self.eat(";") { continue; }
            let (start, pos) = (self.i, self.pos());
            let result = if self.eat("import") {
                let at = self.pos();
                match self.next() {
                    Tok::Ident(n) if n == "horntables" => { self.tables = true; Ok(()) }
                    _ => self.fail(at, "unknown library", "the only library is  horntables"),
                }
            } else if self.eat("struct") {
                self.struct_def()
            } else if self.eat("design") {
                self.design_def()
            } else if self.eat("fn") {
                self.func().map(|f| funcs.push(f))
            } else if self.is("const") {
                self.statement().map(|s| if let Stmt::Decl(d) = s { consts.push(d) })
            } else {
                self.fail(pos, "code must be inside a function", "put it inside  fn main { ... }")
            };
            if let Err(e) = result {
                let line = e.pos.line;
                self.errs.push(e);
                self.recover(line);
                if self.i == start || self.is("}") { self.next(); }
            }
        }
        (consts, funcs)
    }

    fn struct_def(&mut self) -> Res<()> {
        let pos = self.pos();
        let name = self.name()?;
        let index = self.structs.iter().position(|x| x.0 == name).unwrap_or(0);
        if !self.structs[index].1.is_empty() { return self.fail(pos, format!("struct '{name}' is defined twice"), "use another name"); }
        self.expect("{")?;
        let mut fields: Vec<(String, Base)> = vec![];
        while !self.eat("}") {
            if self.eat(",") || self.eat(";") { continue; }
            let at = self.pos();
            let base = self.base()?;
            if matches!(base, Base::Struct(i) if i >= index) { return self.fail(at, "a struct can only contain structs defined above it", "move that struct higher"); }
            let field = self.name()?;
            if fields.iter().any(|f| f.0 == field) { return self.fail(at, format!("field '{field}' is repeated"), "use another name"); }
            fields.push((field, base));
        }
        if fields.is_empty() { return self.fail(pos, "a struct needs at least one field", "for example  string name"); }
        self.structs[index].1 = fields;
        Ok(())
    }

    fn design_def(&mut self) -> Res<()> {
        let pos = self.pos();
        let name = self.name()?;
        let mut parts = ["+", "|", "-", ": ", "", "no"].map(String::from);
        self.expect("{")?;
        while !self.eat("}") {
            if self.eat(",") || self.eat(";") { continue; }
            let at = self.pos();
            let key = self.name()?;
            let names = ["corner", "side", "line", "between", "title", "divider"];
            let Some(k) = names.iter().position(|x| *x == key) else { return self.fail(at, "unknown design setting", format!("use {}", names.join(", "))); };
            self.expect("=")?;
            let Tok::Str(v) = self.next() else { return self.fail(at, format!("{key} needs a value in quotes"), format!("write  {key} = \"*\"")); };
            if k < 3 && v.chars().count() != 1 { return self.fail(at, format!("{key} must be one character"), "for example \"*\""); }
            if key == "divider" && v != "yes" && v != "no" { return self.fail(at, "divider is \"yes\" or \"no\"", "write  divider = \"yes\""); }
            parts[k] = v;
        }
        if ["simple", "double", "grid", "markdown", "plain"].contains(&name.as_str()) { return self.fail(pos, "that design name is built in", "choose another name"); }
        self.designs.push((name, parts));
        Ok(())
    }

    fn func(&mut self) -> Res<Func> {
        let pos = self.pos();
        let name = self.name()?;
        let mut params = vec![];
        if self.eat("(") {
            while !self.eat(")") {
                let p = self.pos();
                let first = self.pos();
                // both  name: type  and  type name  work
                let mut list = false;
                let (n, b) = if self.eat("list") {
                    list = true;
                    let b = self.list_type()?;
                    (self.name()?, b)
                } else if matches!(self.peek(), Tok::Ident(s) if base_of(s).is_some()) {
                    let b = self.base()?;
                    (self.name()?, b)
                } else {
                    let n = self.name()?;
                    self.expect(":")?;
                    list = self.eat("list");
                    (n, if list { self.list_type()? } else { self.base()? })
                };
                let array = self.eat("[");
                if array { self.expect("]")?; }
                let default = if self.eat("=") { Some(self.expr(0)?) } else { None };
                if let Some(d) = &default {
                    let literal = matches!(&d.kind, Kind::Int(_) | Kind::Num(_) | Kind::Str(_) | Kind::Char(_) | Kind::Bool(_))
                        || matches!(&d.kind, Kind::Unary("-", x) if matches!(x.kind, Kind::Int(_) | Kind::Num(_)));
                    if !literal || array || list { return self.fail(d.pos, "a default must be a single fixed value", "for example  name: string = \"friend\""); }
                } else if params.iter().any(|x: &(String, Ty, Pos, Option<Expr>)| x.3.is_some()) {
                    return self.fail(p, "inputs with defaults must come last", "move this input before the ones that have a default");
                }
                params.push((n, Ty { base: b, array: array || list, list, dict: false }, if p.line > 0 { p } else { first }, default));
                if !self.eat(",") { self.expect(")")?; break; }
            }
        }
        let ret = if self.eat("->") { one(self.base()?) } else { one(Base::Void) };
        let body = self.block()?;
        Ok(Func { name, params, ret, body, pos })
    }

    fn block(&mut self) -> Res<Vec<Stmt>> {
        let open = self.pos();
        self.expect("{")?;
        self.depth += 1;
        if self.depth > 100 { return self.fail(open, "blocks are nested too deeply", "move code into functions"); }
        let mut out = vec![];
        loop {
            if self.eat("}") { break; }
            if self.eat(";") { continue; }
            if *self.peek() == Tok::Eof || self.is("fn") {
                return self.fail(open, "this '{' is never closed", "add a matching '}'");
            }
            let start = self.i;
            let result = self.statement().and_then(|s| {
                let same_line = self.pos().line == self.t[self.i - 1].pos.line;
                if same_line && !self.is("}") && !self.is(";") && *self.peek() != Tok::Eof {
                    return self.fail(self.pos(), "unexpected code after the statement", "start a new line");
                }
                Ok(s)
            });
            match result {
                Ok(s) => out.push(s),
                Err(e) => {
                    let line = e.pos.line;
                    self.errs.push(e);
                    self.recover(line);
                    if self.i == start && !self.is("}") { self.next(); }
                }
            }
        }
        self.depth -= 1;
        Ok(out)
    }

    fn decl(&mut self, mode: Mode, ty: Option<Base>, list: bool, pos: Pos) -> Res<Stmt> {
        let name_pos = self.pos();
        let name = self.name()?;
        let (mut array, mut size) = (false, None);
        if !list && self.eat("[") {
            array = true;
            if let Tok::Int(n) = *self.peek() { size = Some(n); self.i += 1; }
            self.expect("]")?;
        }
        let value = if self.eat("=") { Some(self.expr(0)?) } else { None };
        if matches!(value, Some(Expr { kind: Kind::List(_), .. })) { array = true; }
        array |= list;
        if value.is_none() && !list && !(array && size.is_some() && ty.is_some()) {
            return self.fail(pos, format!("'{name}' needs a value"), format!("write  {name} = ..."));
        }
        Ok(Stmt::Decl(Decl { mode, ty, list, array, size, name, value, pos: name_pos }))
    }

    fn statement(&mut self) -> Res<Stmt> {
        let pos = self.pos();
        if let Tok::Ident(word) = self.peek().clone() {
            if let Some(b) = base_of(&word) { self.i += 1; return self.decl(Mode::Typed, Some(b), false, pos); }
            let mode = match word.as_str() { "let" => Some(Mode::Let), "var" => Some(Mode::Var), "const" => Some(Mode::Const), _ => None };
            if let Some(mode) = mode {
                self.i += 1;
                let typed = matches!(self.peek(), Tok::Ident(s) if base_of(s).is_some());
                let ty = if typed { Some(self.base()?) } else { None };
                return self.decl(mode, ty, false, pos);
            }
        }
        if matches!(self.peek(), Tok::Ident(w) if self.structs.iter().any(|x| &x.0 == w))
            && self.t.get(self.i + 1).is_some_and(|t| matches!(t.tok, Tok::Ident(_))) {
            let b = self.base()?;
            return self.decl(Mode::Typed, Some(b), false, pos);
        }
        if self.eat("dict") {
            let base = if self.is("<") { Some(self.list_type()?) } else { None };
            let name_pos = self.pos();
            let name = self.name()?;
            let mut rows = vec![];
            if self.eat("=") {
                self.expect("{")?;
                while !self.eat("}") {
                    let key = self.expr(0)?;
                    self.expect(":")?;
                    rows.push((key, self.expr(0)?));
                    if !self.eat(",") { self.expect("}")?; break; }
                }
            }
            return Ok(Stmt::Dict(name, base, rows, name_pos));
        }
        if self.eat("table") {
            if !self.tables { return self.fail(pos, "tables need the horntables library", "add  import horntables  at the top of the file"); }
            self.expect(".")?;
            self.expect("list")?;
            let base = self.list_type()?;
            let name_pos = self.pos();
            let name = self.name()?;
            self.expect("=")?;
            self.expect("{")?;
            let mut rows = vec![];
            while !self.eat("}") {
                let at = self.pos();
                let Tok::Str(label) = self.next() else {
                    return self.fail(at, "each table row starts with a label in quotes", "write  {\"name: \"name, \"age: \"age}");
                };
                self.eat(":");
                rows.push((label.trim_end_matches([' ', ':']).to_string(), self.expr(0)?));
                if !self.eat(",") { self.expect("}")?; break; }
            }
            return Ok(Stmt::Table(name, base, rows, name_pos));
        }
        if self.eat("list") {
            let b = self.list_type()?;
            return self.decl(Mode::Typed, Some(b), true, pos);
        }
        if self.t.get(self.i + 1).is_some_and(|t| t.tok == Tok::Sym(".")) && self.t.get(self.i + 3).is_some_and(|t| t.tok == Tok::Sym("[")) {
            let target_pos = self.pos();
            let target = Expr { pos: target_pos, kind: Kind::Var(self.name()?) };
            self.i += 1;
            let action_pos = self.pos();
            let action = self.name()?;
            if !["add", "remove", "ls", "rs", "replace", "sort", "reverse", "clear"].contains(&action.as_str()) {
                return self.fail(action_pos, format!("lists have no action '{action}'"), "use add, remove, replace, ls, rs, sort, reverse or clear");
            }
            self.expect("[")?;
            let whole = ["sort", "reverse", "clear"].contains(&action.as_str());
            let index = if whole { Expr { pos: action_pos, kind: Kind::Int(0) } } else { self.expr(0)? };
            self.expect("]")?;
            let value = if self.eat("=") { Some(self.expr(0)?) } else { None };
            let takes_value = !whole && action != "remove";
            if value.is_some() != takes_value {
                let hint = if !takes_value { format!("write  name.{action}[{}]", if whole { "" } else { "1" }) } else { format!("write  name.{action}[1] = value") };
                return self.fail(action_pos, format!("wrong form for '{action}'"), hint);
            }
            return Ok(Stmt::Method(target, action, index, value, action_pos));
        }
        if self.eat("loop") { return Ok(Stmt::Loop(self.block()?)); }
        if self.eat("break") { return Ok(Stmt::Jump(true, pos)); }
        if self.eat("continue") { return Ok(Stmt::Jump(false, pos)); }
        if self.eat("for") {
            self.expect("(")?;
            if self.t.get(self.i + 1).is_some_and(|t| t.tok == Tok::Ident("in".into())) {
                let at = self.pos();
                let name = self.name()?;
                self.i += 1;
                let from = self.expr(0)?;
                self.expect(")")?;
                return Ok(Stmt::Each(name, from, self.block()?, at));
            }
            let cond = self.expr(0)?;
            if !self.eat(",") { return self.fail(self.pos(), "for needs a condition and a step", "write  for(x <= 50, x++)  or  for(c in name)"); }
            let at = self.pos();
            let target = self.expr(0)?;
            let Some(step) = self.change(target)? else { return self.fail(at, "the step must change a variable", "use x++, x--, x += 2 or x = x * 2"); };
            self.expect(")")?;
            return Ok(Stmt::For(cond, Box::new(step), self.block()?));
        }
        if self.eat("if") { return self.if_rest(); }
        if self.eat("while") {
            let c = self.expr(0)?;
            return Ok(Stmt::While(c, self.block()?));
        }
        if self.eat("return") {
            let bare = self.pos().line != pos.line || self.is("}") || self.is(";");
            return Ok(Stmt::Return(if bare { None } else { Some(self.expr(0)?) }, pos));
        }
        let ln = self.is("println");
        if ln || self.is("print") {
            self.i += 1;
            self.expect("(")?;
            let value = if ln && self.is(")") { Expr { pos, kind: Kind::Str(String::new()) } } else { self.expr(0)? };
            let mut newline = ln;
            let mut more = vec![];
            while self.eat(",") {
                if self.eat("nextline") { newline = true; break; }
                more.push(self.expr(0)?);
            }
            self.expect(")")?;
            return Ok(Stmt::Print(value, newline, more));
        }
        let target = self.expr(0)?;
        if self.is("=") && !matches!(target.kind, Kind::Var(_) | Kind::Index(..) | Kind::Field(..)) {
            return self.fail(pos, "you cannot assign to this", "the left side must be a variable or array item");
        }
        if ["=", "++", "--", "+=", "-="].iter().any(|op| self.is(op)) {
            if let Some(change) = self.change(target)? { return Ok(change); }
            return self.fail(pos, "this cannot be changed like that", "use it on a variable");
        }
        if let Kind::Call(name, _) = &target.kind {
            if name == ".write" || name == ".append" { return Ok(Stmt::Call(target)); }
            if let Some(method) = name.strip_prefix('.') {
                if ["add", "remove", "replace", "ls", "rs", "sort", "clear"].contains(&method) {
                    return self.fail(target.pos, "list actions use square brackets", format!("write  name.{method}[...]"));
                }
                return self.fail(target.pos, "this does not change the text", format!("keep the result:  name = name.{method}(...)  or print it"));
            }
            return Ok(Stmt::Call(target));
        }
        let hint = match &target.kind {
            Kind::Var(n) if ["pritn", "prnt", "printl", "printline"].contains(&n.as_str()) => "did you mean print?",
            _ => "assign it, print it, or remove it",
        };
        self.fail(pos, "this line does nothing", hint)
    }

    // x = value, x++, x--, x += n, x -= n
    fn change(&mut self, target: Expr) -> Res<Option<Stmt>> {
        let pos = self.pos();
        if self.eat("=") {
            if !matches!(target.kind, Kind::Var(_) | Kind::Index(..) | Kind::Field(..)) { return Ok(None); }
            return Ok(Some(Stmt::Assign(target, self.expr(0)?)));
        }
        if !matches!(target.kind, Kind::Var(_) | Kind::Index(..) | Kind::Field(..)) { return Ok(None); }
        let (op, amount) = if self.eat("++") { ("+", None) } else if self.eat("--") { ("-", None) }
            else if self.eat("+=") { ("+", Some(self.expr(0)?)) } else if self.eat("-=") { ("-", Some(self.expr(0)?)) }
            else { return Ok(None) };
        let amount = amount.unwrap_or(Expr { pos, kind: Kind::Int(1) });
        let old = target.clone();
        let new = Expr { pos, kind: Kind::Binary(op, Box::new(old), Box::new(amount)) };
        Ok(Some(Stmt::Assign(target, new)))
    }

    fn if_rest(&mut self) -> Res<Stmt> {
        let c = self.expr(0)?;
        let then = self.block()?;
        let mut other = vec![];
        if self.eat("else") {
            if self.eat("if") { other.push(self.if_rest()?); } else { other = self.block()?; }
        }
        Ok(Stmt::If(c, then, other))
    }

    fn expr(&mut self, min: u8) -> Res<Expr> {
        let mut left = self.unary()?;
        let mut count = 0;
        loop {
            let pos = self.pos();
            if pos.line != self.t[self.i - 1].pos.line { break; }
            let Tok::Sym(op) = *self.peek() else { break };
            let level = match op { "||" => 1, "&&" => 2, "==" | "!=" => 3, "<" | ">" | "<=" | ">=" => 4,
                "+" | "-" => 5, "*" | "/" | "%" => 6, _ => break };
            if level <= min { break; }
            count += 1;
            if count > 500 { return self.fail(pos, "expression is too long", "split it into several lines"); }
            self.i += 1;
            let right = self.expr(level)?;
            left = Expr { pos, kind: Kind::Binary(op, Box::new(left), Box::new(right)) };
        }
        Ok(left)
    }

    fn list(&mut self, end: &str) -> Res<Vec<Expr>> {
        let mut v = vec![];
        while !self.eat(end) {
            v.push(self.expr(0)?);
            if !self.eat(",") { self.expect(end)?; break; }
        }
        Ok(v)
    }

    fn unary(&mut self) -> Res<Expr> {
        self.depth += 1;
        let mut r = if self.depth > 200 { self.fail(self.pos(), "expression is nested too deeply", "split it up") } else { self.primary() };
        // text methods: name.upper(), name.strip().lower()
        let mut chain = 0;
        while r.is_ok() && self.is(".") && self.pos().line == self.t[self.i - 1].pos.line {
            chain += 1;
            r = r.and_then(|target| {
                self.i += 1;
                let pos = self.pos();
                if chain > 100 { return self.fail(pos, "this chain is too long", "split it up"); }
                let name = self.name()?;
                if !self.is("(") { return Ok(Expr { pos, kind: Kind::Field(Box::new(target), name) }); }
                self.expect("(")?;
                let mut args = vec![target];
                args.extend(self.list(")")?);
                Ok(Expr { pos, kind: Kind::Call(format!(".{name}"), args) })
            });
        }
        self.depth -= 1;
        r
    }

    fn primary(&mut self) -> Res<Expr> {
        let pos = self.pos();
        let kind = match self.next() {
            Tok::Int(n) => Kind::Int(n),
            Tok::Num(n) => Kind::Num(n),
            Tok::Str(s) => Kind::Str(s),
            Tok::Char(c) => Kind::Char(c),
            Tok::Sym(op @ ("-" | "!")) => Kind::Unary(op, Box::new(self.unary()?)),
            Tok::Sym("(") => { let e = self.expr(0)?; self.expect(")")?; return Ok(e); }
            Tok::Sym("{") => Kind::List(self.list("}")?),
            Tok::Sym("$") => {
                let at = self.pos();
                let v = Expr { pos: at, kind: Kind::Var(self.name()?) };
                self.expect("$")?;
                Kind::Split(Box::new(v))
            }
            Tok::Ident(s) if s == "true" || s == "false" => Kind::Bool(s == "true"),
            Tok::Ident(s) if !KEYWORDS.contains(&s.as_str()) || ((s == "int" || s == "double") && self.is("(")) => {
                if self.eat("(") {
                    Kind::Call(s, self.list(")")?)
                } else {
                    let v = Expr { pos, kind: Kind::Var(s) };
                    if !self.is("[") || self.pos().line != pos.line { return Ok(v); }
                    self.i += 1;
                    let index = self.expr(0)?;
                    self.expect("]")?;
                    Kind::Index(Box::new(v), Box::new(index))
                }
            }
            _ => return self.fail(pos, "expected a value here", "for example a number, \"text\" or a variable"),
        };
        Ok(Expr { pos, kind })
    }
}

// ---------------- Checker and C generator ----------------
const RUNTIME: &str = r#"#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdbool.h>
#include <errno.h>
#include <ctype.h>
#include <math.h>
#include <time.h>
#if defined(_WIN32) && defined(__TINYC__)
#define strtoll _strtoi64
#endif
#define ARRAY(n, t) typedef struct { t *d; long long len, cap; } n;
ARRAY(arr_int, long long) ARRAY(arr_double, double) ARRAY(arr_float, float)
ARRAY(arr_bool, bool) ARRAY(arr_string, const char *) ARRAY(arr_char, char)
typedef struct { char k; long long i; double d; const char *s; } any;
ARRAY(arr_any, any)
typedef struct { const char **k; any *v; long long n, cap; } map;
static any any_int(long long v) { return (any){'i', v, 0, ""}; }
static any any_double(double v) { return (any){'d', 0, v, ""}; }
static any any_float(float v) { return (any){'f', 0, v, ""}; }
static any any_bool(bool v) { return (any){'b', v, 0, ""}; }
static any any_char(char v) { return (any){'c', v, 0, ""}; }
static any any_string(const char *v) { return (any){'s', 0, 0, v}; }
static void print_any(any a, bool quoted) {
    if (a.k == 'i') printf("%lld", a.i);
    else if (a.k == 'd') printf("%.15g", a.d);
    else if (a.k == 'f') printf("%.7g", a.d);
    else if (a.k == 'b') fputs(a.i ? "true" : "false", stdout);
    else if (a.k == 'c') printf(quoted ? "'%c'" : "%c", (char)a.i);
    else printf(quoted ? "\"%s\"" : "%s", a.s);
}
static int order_any(any a, any b) {
    if (a.k != b.k) return a.k - b.k;
    if (a.k == 's') return strcmp(a.s, b.s);
    if (a.k == 'd' || a.k == 'f') return (a.d > b.d) - (a.d < b.d);
    return (a.i > b.i) - (a.i < b.i);
}
static int cmp_any(const void *a, const void *b) { return order_any(*(const any *)a, *(const any *)b); }

static const char *join(const char *a, const char *b) {
    size_t x = strlen(a), y = strlen(b);
    char *r = malloc(x + y + 1);
    if (!r) { fputs("out of memory\n", stderr); exit(1); }
    memcpy(r, a, x);
    memcpy(r + x, b, y + 1);
    return r;
}
static void stop(const char *m, int line) { fflush(stdout); if (line) fprintf(stderr, "runtime error on line %d: %s\n", line, m); else fprintf(stderr, "runtime error: %s\n", m); exit(1); }
static inline long long at(long long i, long long n, int line) { if (i < 0 || i >= n) stop("array index out of range", line); return i; }
static void *room(long long n, size_t size) { void *p = malloc((size_t)(n ? n : 1) * size); if (!p) stop("out of memory", 0); return p; }
static int cmp_string(const void *a, const void *b) { return strcmp(*(const char *const *)a, *(const char *const *)b); }
#define CMP(n, t) static int cmp_##n(const void *a, const void *b) { t x = *(const t *)a, y = *(const t *)b; return (x > y) - (x < y); }
CMP(int, long long) CMP(double, double) CMP(float, float) CMP(bool, bool) CMP(char, char)
#define SAME(a, b) ((a) == (b))
#define LIST(n, t, cmp, same) \
static void n##_replace(n *l, long long i, t v, int line) { l->d[at(i, l->len, line)] = v; } \
static void n##_sort(n *l, long long i, int line) { qsort(l->d, (size_t)l->len, sizeof(t), cmp); } \
static void n##_reverse(n *l, long long i, int line) { for (long long a = 0, b = l->len - 1; a < b; a++, b--) { t x = l->d[a]; l->d[a] = l->d[b]; l->d[b] = x; } } \
static void n##_clear(n *l, long long i, int line) { l->len = 0; } \
static long long n##_find(n a, t v) { for (long long i = 0; i < a.len; i++) if (same(a.d[i], v)) return i; return -1; } \
static void n##_add(n *l, long long i, t v, int line) { \
    if (i < 0) stop("list position cannot be negative", line); \
    if (i > l->len) i = l->len; \
    if (l->len == l->cap) { l->cap = l->cap * 2 + 4; l->d = realloc(l->d, (size_t)l->cap * sizeof(t)); if (!l->d) stop("out of memory", line); } \
    memmove(l->d + i + 1, l->d + i, (size_t)(l->len - i) * sizeof(t)); l->d[i] = v; l->len++; } \
static void n##_remove(n *l, long long i, int line) { \
    at(i, l->len, line); memmove(l->d + i, l->d + i + 1, (size_t)(l->len - i - 1) * sizeof(t)); l->len--; } \
static void n##_ls(n *l, long long i, t v, int line) { \
    at(i, l->len, line); memmove(l->d, l->d + 1, (size_t)i * sizeof(t)); l->d[i] = v; } \
static void n##_rs(n *l, long long i, t v, int line) { \
    at(i, l->len, line); memmove(l->d + i + 1, l->d + i, (size_t)(l->len - i - 1) * sizeof(t)); l->d[i] = v; }
#define TEXT(a, b) (strcmp((a), (b)) == 0)
LIST(arr_int, long long, cmp_int, SAME) LIST(arr_double, double, cmp_double, SAME) LIST(arr_float, float, cmp_float, SAME)
#define ANY(a, b) (order_any((a), (b)) == 0)
LIST(arr_any, any, cmp_any, ANY)
LIST(arr_bool, bool, cmp_bool, SAME) LIST(arr_string, const char *, cmp_string, TEXT) LIST(arr_char, char, cmp_char, SAME)
static const char *text_of(any a) {
    if (a.k == 's') return a.s;
    char *s = room(64, 1);
    if (a.k == 'i') snprintf(s, 64, "%lld", a.i);
    else if (a.k == 'd') snprintf(s, 64, "%.15g", a.d);
    else if (a.k == 'f') snprintf(s, 64, "%.7g", a.d);
    else if (a.k == 'b') return a.i ? "true" : "false";
    else snprintf(s, 64, "%c", (char)a.i);
    return s;
}
static int width(const char *s) {
    int n = 0;
    for (; *s; s++) {
        if (*s == 27) { while (s[1] && *s != 'm') s++; continue; }
        if ((*s & 0xC0) != 0x80) n++;
    }
    return n;
}
static void fill(char c, int n) { while (n-- > 0) putchar(c); }
static void cell(const char *s, int w) { fputs(s, stdout); fill(' ', w - width(s)); }
static void print_table(map *t, int style) {
    int kw = style == 3 ? 5 : 0, vw = style == 3 ? 5 : 0, all = 0;
    for (long long i = 0; i < t->n; i++) {
        int k = width(t->k[i]), v = width(text_of(t->v[i]));
        if (k > kw) kw = k;
        if (v > vw) vw = v;
        if (k + v + 2 > all) all = k + v + 2;
    }
    char line = style == 1 ? '=' : '-';
#define RULE1 (putchar('+'), fill(line, all + 2), puts("+"))
#define RULE2 (putchar('+'), fill('-', kw + 2), putchar('+'), fill('-', vw + 2), puts("+"))
    if (style < 2) RULE1;
    if (style == 2) RULE2;
    if (style == 3) { fputs("| ", stdout); cell("Field", kw); fputs(" | ", stdout); cell("Value", vw); puts(" |"); putchar('|'); fill('-', kw + 2); putchar('|'); fill('-', vw + 2); puts("|"); }
    for (long long i = 0; i < t->n; i++) {
        const char *v = text_of(t->v[i]);
        if (style < 2) { printf("| %s: %s", t->k[i], v); fill(' ', all - width(t->k[i]) - width(v) - 2); puts(" |"); }
        else if (style == 4) printf("%s: %s\n", t->k[i], v);
        else { fputs("| ", stdout); cell(t->k[i], kw); fputs(" | ", stdout); cell(v, vw); puts(" |"); if (style == 2) RULE2; }
    }
    if (style < 2) RULE1;
}
static void print_box(map *t, const char *corner, const char *side, const char *line, const char *between, const char *title, const char *divider) {
    int all = width(title), mid = width(between);
    for (long long i = 0; i < t->n; i++) { int w = width(t->k[i]) + width(text_of(t->v[i])) + mid; if (w > all) all = w; }
#define EDGE do { fputs(corner, stdout); for (int j = 0; j < all + 2; j++) fputs(line, stdout); puts(corner); } while (0)
    EDGE;
    if (*title) { printf("%s ", side); cell(title, all); printf(" %s\n", side); EDGE; }
    for (long long i = 0; i < t->n; i++) {
        const char *v = text_of(t->v[i]);
        if (i && !strcmp(divider, "yes")) EDGE;
        printf("%s %s%s%s", side, t->k[i], between, v); fill(' ', all - width(t->k[i]) - width(v) - mid); printf(" %s\n", side);
    }
    EDGE;
}
static const char *read_line(const char *prompt) {
    fputs(prompt, stdout); fflush(stdout);
    size_t cap = 64, n = 0; int c; char *s = room(cap, 1);
    while ((c = getchar()) != EOF && c != '\n') {
        if (n + 1 >= cap) { s = realloc(s, cap *= 2); if (!s) stop("out of memory", 0); }
        if (c != '\r') s[n++] = (char)c;
    }
    s[n] = 0;
    return s;
}
static const char *answer(const char *prompt) {
    const char *s = read_line(prompt);
    if (!*s && feof(stdin)) stop("input ended before a value was typed", 0);
    return s;
}
static long long read_int(const char *p) {
    for (;;) { const char *s = answer(p); char *e; errno = 0; long long v = strtoll(s, &e, 10);
        while (*e == ' ') e++;
        if (e != s && !*e && !errno) return v;
        puts("Please type a whole number."); }
}
static double read_double(const char *p) {
    for (;;) { const char *s = answer(p); char *e; double v = strtod(s, &e);
        while (*e == ' ') e++;
        if (e != s && !*e) return v;
        puts("Please type a number."); }
}
static float read_float(const char *p) { return (float)read_double(p); }
static bool read_bool(const char *p) {
    for (;;) { const char *s = answer(p);
        if (!strcmp(s, "true")) return true;
        if (!strcmp(s, "false")) return false;
        puts("Please type true or false."); }
}
static char read_char(const char *p) {
    for (;;) { const char *s = answer(p); if (strlen(s) == 1) return s[0]; puts("Please type one character."); }
}
static const char *reversed(const char *s) {
    size_t n = strlen(s), out = 0, end = n;
    char *r = room(n + 1, 1);
    while (end > 0) {
        size_t start = end - 1;
        while (start > 0 && (s[start] & 0xC0) == 0x80) start--;
        memcpy(r + out, s + start, end - start);
        out += end - start;
        end = start;
    }
    r[n] = 0;
    return r;
}
static char *copy(const char *s) { size_t n = strlen(s) + 1; char *r = room(n, 1); memcpy(r, s, n); return r; }
static const char *h_upper(const char *s) { char *r = copy(s); for (char *p = r; *p; p++) *p = (char)toupper((unsigned char)*p); return r; }
static const char *h_lower(const char *s) { char *r = copy(s); for (char *p = r; *p; p++) *p = (char)tolower((unsigned char)*p); return r; }
static const char *h_capitalize(const char *s) { char *r = (char *)h_lower(s); *r = (char)toupper((unsigned char)*r); return r; }
static const char *h_title(const char *s) {
    char *r = (char *)h_lower(s); bool start = true;
    for (char *p = r; *p; p++) { if (start) *p = (char)toupper((unsigned char)*p); start = *p == ' '; }
    return r;
}
static const char *h_swapcase(const char *s) {
    char *r = copy(s);
    for (char *p = r; *p; p++) *p = (char)(islower((unsigned char)*p) ? toupper((unsigned char)*p) : tolower((unsigned char)*p));
    return r;
}
static const char *h_reverse(const char *s) { return reversed(s); }
static const char *h_strip(const char *s) {
    while (isspace((unsigned char)*s)) s++;
    char *r = copy(s); size_t n = strlen(r);
    while (n && isspace((unsigned char)r[n - 1])) r[--n] = 0;
    return r;
}
static long long h_find(const char *s, const char *part) { const char *p = strstr(s, part); return p ? p - s : -1; }
static long long h_count(const char *s, const char *part) {
    long long n = 0; size_t len = strlen(part);
    if (len) for (const char *p = s; (p = strstr(p, part)); p += len) n++;
    return n;
}
static const char *h_replace(const char *s, const char *old, const char *new) {
    size_t o = strlen(old), n = strlen(new);
    if (!o) return s;
    char *r = room((long long)(strlen(s) + (size_t)h_count(s, old) * n + 1), 1), *w = r;
    const char *p;
    while ((p = strstr(s, old))) { memcpy(w, s, (size_t)(p - s)); w += p - s; memcpy(w, new, n); w += n; s = p + o; }
    strcpy(w, s);
    return r;
}
static const char *h_repeat(const char *s, long long times) {
    size_t len = strlen(s);
    if (times < 0 || !len) times = 0;
    if (len && times > (long long)(100000000 / len)) stop("repeated text is too long", 0);
    char *r = room((long long)(len * (size_t)times + 1), 1);
    for (long long i = 0; i < times; i++) memcpy(r + (size_t)i * len, s, len);
    r[len * (size_t)times] = 0;
    return r;
}
static bool h_contains(const char *s, const char *part) { return strstr(s, part) != NULL; }
static bool h_startswith(const char *s, const char *part) { return strncmp(s, part, strlen(part)) == 0; }
static bool h_endswith(const char *s, const char *part) { size_t a = strlen(s), b = strlen(part); return a >= b && strcmp(s + a - b, part) == 0; }
static bool h_isdigit(const char *s) { if (!*s) return false; for (; *s; s++) if (!isdigit((unsigned char)*s)) return false; return true; }
static map *map_new(void) { map *m = room(1, sizeof(map)); m->k = NULL; m->v = NULL; m->n = m->cap = 0; return m; }
static long long map_find(map *m, const char *k) { for (long long i = 0; i < m->n; i++) if (!strcmp(m->k[i], k)) return i; return -1; }
static void map_set(map *m, const char *k, any v) {
    long long i = map_find(m, k);
    if (i < 0) {
        if (m->n == m->cap) { m->cap = m->cap * 2 + 4; m->k = realloc(m->k, (size_t)m->cap * sizeof *m->k); m->v = realloc(m->v, (size_t)m->cap * sizeof *m->v); if (!m->k || !m->v) stop("out of memory", 0); }
        i = m->n++; m->k[i] = k;
    }
    m->v[i] = v;
}
static void no_key(const char *k, int line) { fflush(stdout); fprintf(stderr, "runtime error on line %d: key \"%s\" not found\n", line, k); exit(1); }
static any map_get(map *m, const char *k, int line) { long long i = map_find(m, k); if (i < 0) no_key(k, line); return m->v[i]; }
static void map_remove(map *m, const char *k, int line) {
    long long i = map_find(m, k); if (i < 0) no_key(k, line);
    memmove(m->k + i, m->k + i + 1, (size_t)(m->n - i - 1) * sizeof *m->k); memmove(m->v + i, m->v + i + 1, (size_t)(m->n - i - 1) * sizeof *m->v); m->n--;
}
static void print_dict(map *m) {
    putchar('{');
    for (long long i = 0; i < m->n; i++) { printf("%s\"%s\": ", i ? ", " : "", m->k[i]); print_any(m->v[i], true); }
    putchar('}');
}
static arr_string *h_split(const char *s, const char *sep, int line) {
    size_t n = strlen(sep);
    if (!n) stop("split needs a separator", line);
    arr_string *l = room(1, sizeof *l); l->d = NULL; l->len = l->cap = 0;
    for (;;) {
        const char *end = strstr(s, sep);
        size_t len = end ? (size_t)(end - s) : strlen(s);
        char *part = room((long long)len + 1, 1); memcpy(part, s, len); part[len] = 0;
        arr_string_add(l, l->len, part, line);
        if (!end) return l;
        s = end + n;
    }
}
static const char *h_join(const char *sep, const char **items, long long n) {
    size_t total = 1, a = strlen(sep);
    for (long long i = 0; i < n; i++) total += strlen(items[i]) + a;
    char *r = room((long long)total, 1), *w = r;
    for (long long i = 0; i < n; i++) {
        if (i) { memcpy(w, sep, a); w += a; }
        size_t len = strlen(items[i]); memcpy(w, items[i], len); w += len;
    }
    *w = 0;
    return r;
}
static void file_put(const char *path, const char *text, const char *mode, int line) {
    FILE *f = fopen(path, mode);
    if (!f) stop("cannot write the file", line);
    int bad = fputs(text, f) < 0;
    if (fclose(f) || bad) stop("cannot write the file", line);
}
static void file_write(const char *p, const char *t, int line) { file_put(p, t, "w", line); }
static void file_append(const char *p, const char *t, int line) { file_put(p, t, "a", line); }
static bool file_exists(const char *p, int line) { FILE *f = fopen(p, "r"); if (f) fclose(f); return f != NULL; }
static const char *file_read(const char *path, int line) {
    FILE *f = fopen(path, "r");
    if (!f) stop("cannot open the file", line);
    size_t cap = 256, n = 0; char *s = room((long long)cap, 1); int c;
    while ((c = getc(f)) != EOF) {
        if (n + 1 >= cap) { s = realloc(s, cap *= 2); if (!s) stop("out of memory", line); }
        s[n++] = (char)c;
    }
    fclose(f); s[n] = 0;
    return s;
}
static long long to_int(const char *s, int line) { char *e; errno = 0; long long v = strtoll(s, &e, 10); if (e == s || *e || errno) stop("this text is not a whole number", line); return v; }
static double to_double(const char *s, int line) { char *e; double v = strtod(s, &e); if (e == s || *e) stop("this text is not a number", line); return v; }
static long long h_random(long long a, long long b, int line) {
    static bool seeded = false;
    if (!seeded) { srand((unsigned)time(NULL)); seeded = true; }
    if (b < a) stop("random needs the smaller number first", line);
    unsigned long long r = 0;
    for (int i = 0; i < 5; i++) r = (r << 15) ^ (unsigned long long)(rand() & 0x7fff);
    unsigned long long span = (unsigned long long)b - (unsigned long long)a + 1;
    return (long long)((unsigned long long)a + (span ? r % span : r));
}
static const char *styled(const char *code, const char *s) {
    size_t n = strlen(code) + strlen(s) + 10;
    char *r = room((long long)n, 1);
    snprintf(r, n, "\033[%sm%s\033[0m", code, s);
    return r;
}
static const char *h_color(const char *s, const char *name) {
    static const char *names[] = {"black", "red", "green", "yellow", "blue", "magenta", "cyan", "white"};
    static const char *codes[] = {"30", "31", "32", "33", "34", "35", "36", "37"};
    for (int i = 0; i < 8; i++) if (!strcmp(name, names[i])) return styled(codes[i], s);
    stop("unknown color (use black, red, green, yellow, blue, magenta, cyan or white)", 0);
    return s;
}
static const char *h_bold(const char *s) { return styled("1", s); }
static const char *h_underline(const char *s) { return styled("4", s); }
#ifdef _WIN32
__declspec(dllimport) void *__stdcall GetStdHandle(unsigned long);
__declspec(dllimport) int __stdcall GetConsoleMode(void *, unsigned long *);
__declspec(dllimport) int __stdcall SetConsoleMode(void *, unsigned long);
static void enable_color(void) { void *h = GetStdHandle((unsigned long)-11); unsigned long m; if (GetConsoleMode(h, &m)) SetConsoleMode(h, m | 4); }
#else
static void enable_color(void) {}
#endif
static long long h_round(double v) { return (long long)(v < 0 ? v - 0.5 : v + 0.5); }
static void split_into(arr_string *l, const char *text) {
    while (*text) {
        const char *end = strchr(text, ',');
        if (!end) end = text + strlen(text);
        const char *a = text, *b = end;
        while (a < b && *a == ' ') a++;
        while (b > a && b[-1] == ' ') b--;
        if (b > a) { char *part = room(b - a + 1, 1); memcpy(part, a, (size_t)(b - a)); part[b - a] = 0; arr_string_add(l, l->len, part, 0); }
        text = *end ? end + 1 : end;
    }
}
static inline long long divide(long long a, long long b, int mod, int line) {
    if (b == 0) stop("division by zero", line);
    if (b == -1) return mod ? 0 : (long long)(0ULL - (unsigned long long)a);
    return mod ? a % b : a / b;
}
"#;

fn ctype(t: Ty) -> String {
    if t.dict || t.base == Base::Table { return "map *".into(); }
    if let Base::Struct(i) = t.base { return format!("struct s{i}"); }
    let n = match t.base { Base::Int => "long long", Base::Double => "double", Base::Float => "float", Base::Bool => "bool",
        Base::Str => "const char *", Base::Char => "char", Base::Any => "any", _ => "void" };
    if t.array { format!("arr_{}{}", show(one(t.base)), if t.list { " *" } else { "" }) } else { n.into() }
}

fn dot(t: Ty) -> &'static str { if t.list { "->" } else { "." } }

fn cstr(s: &str) -> String {
    format!("\"{}\"", s.bytes().map(|b| format!("\\{:03o}", b)).collect::<String>())
}

fn special(t: Ty) -> bool { t.dict || t.base == Base::Table || matches!(t.base, Base::Struct(_)) }

fn numeric(b: Base) -> bool { matches!(b, Base::Int | Base::Double | Base::Float) }

fn fits(want: Ty, got: Ty) -> bool {
    want == got || (want.base == Base::Unknown || got.base == Base::Unknown)
        || (!want.array && !got.array && !want.dict && !got.dict && numeric(want.base) && numeric(got.base)
            && (want.base != Base::Int) && (got.base != Base::Void))
}

// "did you mean ...?" using edit distance
fn closest<'a>(name: &str, options: impl Iterator<Item = &'a String>) -> Option<&'a String> {
    let distance = |a: &str, b: &str| {
        let b: Vec<char> = b.chars().collect();
        let mut row: Vec<usize> = (0..=b.len()).collect();
        for (i, x) in a.chars().enumerate() {
            let mut diag = row[0];
            row[0] = i + 1;
            for j in 0..b.len() {
                let up = row[j + 1];
                row[j + 1] = (diag + (x != b[j]) as usize).min(up + 1).min(row[j] + 1);
                diag = up;
            }
        }
        row[b.len()]
    };
    options.map(|o| (distance(name, o), o)).filter(|(d, _)| *d <= 2 && *d < name.len()).min_by_key(|x| x.0).map(|x| x.1)
}

struct Var { c: String, ty: Ty, mode: Mode, pos: Pos }

#[derive(Default)]
struct Gen {
    funcs: HashMap<String, (Vec<Ty>, Ty)>,
    scopes: Vec<HashMap<String, Var>>,
    out: String,
    n: usize,
    ret: Option<Ty>,
    loops: Vec<Option<String>>,
    defaults: HashMap<String, Vec<Expr>>,
    structs: Vec<(String, Vec<(String, Base)>)>,
    designs: Vec<(String, [String; 6])>,
    errs: Vec<Diag>,
}

impl Gen {
    fn error(&mut self, pos: Pos, msg: impl Into<String>, hint: impl Into<String>) {
        self.errs.push(Diag { pos, msg: msg.into(), hint: hint.into() });
    }
    fn fresh(&mut self) -> usize { self.n += 1; self.n }
    fn temp(&mut self, ty: Ty, value: String) -> (String, Ty) {
        let t = format!("t{}", self.fresh());
        self.out += &format!("{} {t} = {value};\n", ctype(ty));
        (t, ty)
    }

    fn lookup(&mut self, name: &str, pos: Pos) -> Option<(String, Ty, Mode)> {
        for s in self.scopes.iter().rev() {
            if let Some(v) = s.get(name) {
                return Some((v.c.clone(), v.ty, v.mode));
            }
        }
        let hint = match closest(name, self.scopes.iter().flat_map(|s| s.keys())) {
            Some(n) => format!("did you mean '{n}'?"),
            None => format!("declare it first, or write \"{name}\" if you meant text"),
        };
        self.error(pos, format!("unknown variable '{name}'"), hint);
        None
    }

    // Generate a value that must have type `want`.
    fn value(&mut self, e: &Expr, want: Ty) -> String {
        // char a = "A" is allowed
        if want == one(Base::Char) {
            if let Kind::Str(s) = &e.kind {
                if s.len() == 1 { return format!("{}", s.as_bytes()[0]); }
            }
        }
        if !want.array && matches!(want.base, Base::Int | Base::Double | Base::Float | Base::Bool | Base::Char) {
            if let Kind::Call(name, args) = &e.kind {
                if name == "input" && args.len() <= 1 {
                    let prompt = match args.first() { Some(a) => self.value(a, one(Base::Str)), None => "\"\"".into() };
                    return self.temp(want, format!("read_{}({prompt})", show(want))).0;
                }
            }
        }
        let (code, got) = self.expr(e);
        if want == one(Base::Any) && !got.array && got.base != Base::Void && !special(got) {
            return match got.base {
                Base::Any | Base::Unknown => code,
                b => { let n = show(one(b)); self.temp(want, format!("any_{n}({code})")).0 }
            };
        }
        if !fits(want, got) {
            let hint = if want.base == Base::Int && numeric(got.base) { "use double for decimal numbers" } else if want.base == Base::Str { "for mixed types use  list<any>" } else { "change the value or the type" };
            self.error(e.pos, format!("expected {}, found {}", show(want), show(got)), hint);
        }
        code
    }

    fn expr(&mut self, e: &Expr) -> (String, Ty) {
        let bad = (String::from("0"), UNKNOWN);
        match &e.kind {
            Kind::Int(n) => (format!("{n}LL"), one(Base::Int)),
            Kind::Num(n) => (if n.is_finite() { format!("{n:?}") } else { "(1.0/0.0)".into() }, one(Base::Double)),
            Kind::Str(s) => (cstr(s), one(Base::Str)),
            Kind::Char(c) => (format!("{c}"), one(Base::Char)),
            Kind::Bool(b) => (b.to_string(), one(Base::Bool)),
            Kind::Var(name) => match self.lookup(name, e.pos) {
                Some((c, t, _)) => self.temp(t, c),
                None => bad,
            },
            Kind::Split(_) => { self.error(e.pos, "$name$ only works inside a list<string>", "write  list<string> names = {$name$}"); bad }
            Kind::List(_) => { self.error(e.pos, "a list is only allowed when declaring an array", "write  int x[] = {1, 2}"); bad }
            Kind::Field(..) => match self.place(e) { Some((c, t)) => self.temp(t, c), None => bad },
            Kind::Index(array, index) => {
                let (a, at) = self.expr(array);
                if at.dict || at.base == Base::Table {
                    let key = self.value(index, one(Base::Str));
                    let get = format!("map_get({a}, {key}, {})", e.pos.line);
                    let base = if at.dict { at.base } else { Base::Any };
                    let part = match base { Base::Int => ".i", Base::Double | Base::Float => ".d", Base::Bool | Base::Char => ".i", Base::Str => ".s", _ => "" };
                    return self.temp(one(base), format!("{get}{part}"));
                }
                let i = self.value(index, one(Base::Int));
                if !at.array {
                    if at != UNKNOWN { self.error(e.pos, format!("{} is not an array", show(at)), "remove the [ ]"); }
                    return bad;
                }
                self.temp(one(at.base), format!("{a}{0}d[at({i}, {a}{0}len, {1})]", dot(at), e.pos.line))
            }
            Kind::Unary(op, x) => {
                if *op == "!" {
                    let v = self.value(x, one(Base::Bool));
                    return self.temp(one(Base::Bool), format!("!{v}"));
                }
                let (v, t) = self.expr(x);
                if t.array || t.dict || !numeric(t.base) {
                    if t != UNKNOWN { self.error(e.pos, format!("cannot negate {}", show(t)), "'-' needs a number"); }
                    return bad;
                }
                self.temp(t, format!("-{v}"))
            }
            Kind::Binary(op, a, b) if *op == "&&" || *op == "||" => {
                let left = self.value(a, one(Base::Bool));
                let (r, t) = self.temp(one(Base::Bool), left);
                self.out += &format!("if ({}{r}) {{\n", if *op == "&&" { "" } else { "!" });
                let right = self.value(b, one(Base::Bool));
                self.out += &format!("{r} = {right};\n}}\n");
                (r, t)
            }
            Kind::Binary(op, a, b) => {
                let (x, tx) = self.expr(a);
                let (y, ty) = self.expr(b);
                if tx == UNKNOWN || ty == UNKNOWN { return bad; }
                if special(tx) || special(ty) {
                    self.error(e.pos, "you cannot use operators on a whole struct, dict or table", "use one field or one value");
                    return bad;
                }
                if tx == one(Base::Any) || ty == one(Base::Any) {
                    self.error(e.pos, "items of a list<any> can only be stored and printed", "keep a typed variable if you need to calculate or compare");
                    return bad;
                }
                let scalar = !tx.array && !ty.array;
                let nums = scalar && numeric(tx.base) && numeric(ty.base);
                let same = scalar && tx == ty && tx.base != Base::Void;
                let wide = if tx.base == Base::Double || ty.base == Base::Double { Base::Double }
                    else if tx.base == Base::Float || ty.base == Base::Float { Base::Float } else { Base::Int };
                let boolean = one(Base::Bool);
                match *op {
                    "+" if same && tx.base == Base::Str => self.temp(tx, format!("join({x}, {y})")),
                    "==" | "!=" if same && tx.base == Base::Str => self.temp(boolean, format!("strcmp({x}, {y}) {op} 0")),
                    "==" | "!=" if same || nums => self.temp(boolean, format!("{x} {op} {y}")),
                    "<" | ">" | "<=" | ">=" if nums || (same && tx.base == Base::Char) => self.temp(boolean, format!("{x} {op} {y}")),
                    "/" | "%" if nums && wide == Base::Int => {
                        if matches!(b.kind, Kind::Int(0)) { self.error(e.pos, "division by zero", "divide by a number other than 0"); }
                        self.temp(one(wide), format!("divide({x}, {y}, {}, {})", (*op == "%") as u8, e.pos.line))
                    }
                    "+" | "-" | "*" | "/" if nums => self.temp(one(wide), format!("{x} {op} {y}")),
                    _ => {
                        self.error(e.pos, format!("cannot use '{op}' on {} and {}", show(tx), show(ty)), "both sides need matching types");
                        bad
                    }
                }
            }
            Kind::Call(name, args) => {
                if let Some(i) = self.structs.iter().position(|x| &x.0 == name) {
                    let fields = self.structs[i].1.clone();
                    if fields.len() != args.len() {
                        self.error(e.pos, format!("'{name}' needs {} value(s), but got {}", fields.len(), args.len()), "give one value for each field, in order");
                        return bad;
                    }
                    let values: Vec<String> = args.iter().zip(fields).map(|(a, f)| self.value(a, one(f.1))).collect();
                    return self.temp(one(Base::Struct(i)), format!("(struct s{i}){{{}}}", values.join(", ")));
                }
                if name.starts_with('.') && matches!(args.first(), Some(Expr { kind: Kind::Var(v), .. }) if v == "file")
                    && !self.scopes.iter().any(|s| s.contains_key("file")) {
                    let (wanted, ret) = match name.as_str() {
                        ".write" | ".append" => (2, Base::Void), ".read" => (1, Base::Str), ".exists" => (1, Base::Bool),
                        _ => { self.error(e.pos, "files have no such action", "use file.write, file.append, file.read or file.exists"); return bad; }
                    };
                    if args.len() != wanted + 1 { self.error(e.pos, format!("this needs {wanted} value(s)"), "for example  file.write(\"a.txt\", \"hi\")"); return bad; }
                    let values: Vec<String> = args[1..].iter().map(|a| self.value(a, one(Base::Str))).collect();
                    let call = format!("file_{}({}, {})", &name[1..], values.join(", "), e.pos.line);
                    if ret == Base::Void { self.out += &format!("{call};\n"); return (String::new(), one(ret)); }
                    return self.temp(one(ret), call);
                }
                let strings = Ty { base: Base::Str, array: true, list: true, dict: false };
                if name == ".split" && args.len() == 2 {
                    let text = self.value(&args[0], one(Base::Str));
                    let sep = self.value(&args[1], one(Base::Str));
                    return self.temp(strings, format!("h_split({text}, {sep}, {})", e.pos.line));
                }
                if name == ".join" && args.len() == 2 {
                    let sep = self.value(&args[0], one(Base::Str));
                    let (items, count) = if let Kind::List(list) = &args[1].kind {
                        let mut v: Vec<String> = list.iter().map(|x| self.value(x, one(Base::Str))).collect();
                        let count = v.len().to_string();
                        if v.is_empty() { v.push("\"\"".into()); }
                        let tmp = format!("j{}", self.fresh());
                        self.out += &format!("const char *{tmp}[] = {{{}}};\n", v.join(", "));
                        (tmp, count)
                    } else {
                        let (a, t) = self.expr(&args[1]);
                        if !t.array || t.base != Base::Str {
                            if t != UNKNOWN { self.error(args[1].pos, "join needs a list of strings", "for example  \", \".join(names)"); }
                            return bad;
                        }
                        (format!("{a}{}d", dot(t)), format!("{a}{}len", dot(t)))
                    };
                    return self.temp(one(Base::Str), format!("h_join({sep}, {items}, {count})"));
                }
                if let Some(method) = name.strip_prefix('.') {
                    use Base::{Bool, Int, Str};
                    const METHODS: [(&str, &[Base], Base); 19] = [
                        ("upper", &[], Str), ("lower", &[], Str), ("small", &[], Str), ("capitalize", &[], Str),
                        ("title", &[], Str), ("swapcase", &[], Str), ("reverse", &[], Str), ("strip", &[], Str),
                        ("replace", &[Str, Str], Str), ("repeat", &[Int], Str), ("count", &[Str], Int), ("find", &[Str], Int),
                        ("contains", &[Str], Bool), ("startswith", &[Str], Bool), ("endswith", &[Str], Bool), ("isdigit", &[], Bool),
                        ("color", &[Str], Str), ("bold", &[], Str), ("underline", &[], Str),
                    ];
                    let Some((_, params, ret)) = METHODS.iter().find(|m| m.0 == method) else {
                        let names: Vec<String> = METHODS.iter().map(|m| m.0.to_string()).collect();
                        let hint = closest(method, names.iter()).map(|n| format!("did you mean '{n}'?")).unwrap_or(format!("text methods: {}", names.join(", ")));
                        self.error(e.pos, format!("text has no method '{method}'"), hint);
                        return bad;
                    };
                    if args.len() != params.len() + 1 {
                        self.error(e.pos, format!("'{method}' takes {} value(s)", params.len()), "check the brackets");
                        return bad;
                    }
                    let mut values = vec![self.value(&args[0], one(Str))];
                    for (a, b) in args[1..].iter().zip(params.iter()) { values.push(self.value(a, one(*b))); }
                    let function = match method { "small" => "lower", other => other };
                    return self.temp(one(*ret), format!("h_{function}({})", values.join(", ")));
                }
                if name == "len" && args.len() == 1 {
                    let (a, t) = self.expr(&args[0]);
                    if t.dict || t.base == Base::Table { return self.temp(one(Base::Int), format!("{a}->n")); }
                    if t.array { return self.temp(one(Base::Int), format!("{a}{}len", dot(t))); }
                    if t == one(Base::Str) { return self.temp(one(Base::Int), format!("(long long)strlen({a})")); }
                    self.error(e.pos, "len needs an array or string", "for example len(students)");
                    return bad;
                }
                if name == "reverse" && args.len() == 1 {
                    let (v, t) = self.expr(&args[0]);
                    if t == one(Base::Str) { return self.temp(t, format!("reversed({v})")); }
                    if t != UNKNOWN { self.error(e.pos, "reverse() makes a reversed string", "for a list use  name.reverse[], or  for(x in reverse(name))"); }
                    return bad;
                }
                if name == "input" {
                    if args.len() > 1 { self.error(e.pos, "input takes one prompt", "write  input(\"Your name: \")"); return bad; }
                    let prompt = match args.first() { Some(a) => self.value(a, one(Base::Str)), None => "\"\"".into() };
                    return self.temp(one(Base::Str), format!("read_line({prompt})"));
                }
                if (name == "find" || name == "contains") && args.len() == 2 {
                    let (a, t) = self.expr(&args[0]);
                    if name == "contains" && (t.dict || t.base == Base::Table) {
                        let key = self.value(&args[1], one(Base::Str));
                        return self.temp(one(Base::Bool), format!("map_find({a}, {key}) >= 0"));
                    }
                    if !t.array {
                        self.error(e.pos, format!("{name} needs a list or array"), format!("for example {name}(nums, 5)"));
                        return bad;
                    }
                    let v = self.value(&args[1], one(t.base));
                    let call = format!("arr_{}_find({}{a}, {v})", show(one(t.base)), if t.list { "*" } else { "" });
                    return if name == "find" { self.temp(one(Base::Int), call) } else { self.temp(one(Base::Bool), format!("{call} >= 0")) };
                }
                if !self.funcs.contains_key(name) {
                    if let Some(result) = self.builtin(name, args, e.pos) { return result; }
                }
                let Some((params, ret)) = self.funcs.get(name).cloned() else {
                    let hint = closest(name, self.funcs.keys()).map(|n| format!("did you mean '{n}'?")).unwrap_or(format!("create it with  fn {name}() {{ }}"));
                    self.error(e.pos, format!("unknown function '{name}'"), hint);
                    return bad;
                };
                let mut args = args.clone();
                let defaults = self.defaults.get(name).cloned().unwrap_or_default();
                if args.len() < params.len() && args.len() + defaults.len() >= params.len() {
                    let skip = args.len() + defaults.len() - params.len();
                    args.extend_from_slice(&defaults[skip..]);
                }
                if params.len() != args.len() {
                    self.error(e.pos, format!("'{name}' takes {} value(s), but got {}", params.len(), args.len()), "check the function's definition");
                    return bad;
                }
                let values: Vec<String> = args.iter().zip(params).map(|(a, t)| self.value(a, t)).collect();
                let call = format!("fn_{name}({})", values.join(", "));
                if ret.base == Base::Void {
                    self.out += &format!("{call};\n");
                    (String::new(), ret)
                } else {
                    self.temp(ret, call)
                }
            }
        }
    }

    // a variable or field that can be read or written
    fn place(&mut self, e: &Expr) -> Option<(String, Ty)> {
        match &e.kind {
            Kind::Var(n) => self.lookup(n, e.pos).map(|v| (v.0, v.1)),
            Kind::Field(target, field) => {
                let (c, t) = match &target.kind {
                    Kind::Var(_) | Kind::Field(..) => self.place(target)?,
                    _ => self.expr(target),
                };
                let Base::Struct(i) = t.base else {
                    if t != UNKNOWN { self.error(e.pos, format!("{} has no fields", show(t)), "only a struct has  .name"); }
                    return None;
                };
                match self.structs[i].1.iter().find(|f| &f.0 == field) {
                    Some(f) => Some((format!("{c}.f_{field}"), one(f.1))),
                    None => {
                        let names: Vec<String> = self.structs[i].1.iter().map(|f| f.0.clone()).collect();
                        let msg = format!("struct '{}' has no field '{field}'", self.structs[i].0);
                        self.error(e.pos, msg, format!("its fields are: {}", names.join(", ")));
                        None
                    }
                }
            }
            _ => None,
        }
    }

    fn builtin(&mut self, name: &str, args: &[Expr], pos: Pos) -> Option<(String, Ty)> {
        let count = match name { "str" | "int" | "double" | "abs" | "sqrt" | "round" => 1, "min" | "max" | "pow" | "random" => 2, _ => return None };
        let bad = Some(("0".to_string(), UNKNOWN));
        if args.len() != count { self.error(pos, format!("'{name}' takes {count} value(s)"), "check the brackets"); return bad; }
        let values: Vec<(String, Ty)> = args.iter().map(|a| self.expr(a)).collect();
        if values.iter().any(|v| v.1 == UNKNOWN) { return bad; }
        let (x, t) = values[0].clone();
        let single = values.iter().all(|v| !v.1.array && !special(v.1));
        let numbers = single && values.iter().all(|v| numeric(v.1.base));
        let ok = match name { "str" => single && t.base != Base::Void, "int" | "double" => single && (numeric(t.base) || t.base == Base::Str), _ => numbers };
        if !ok { self.error(pos, format!("'{name}' cannot use this value"), "check the type you are passing"); return bad; }
        let wide = if values.iter().any(|v| v.1.base != Base::Int) { Base::Double } else { Base::Int };
        let y = values.get(1).map(|v| v.0.clone()).unwrap_or_default();
        Some(match name {
            "str" => { let v = if t.base == Base::Any { x } else { format!("any_{}({x})", show(t)) }; self.temp(one(Base::Str), format!("text_of({v})")) }
            "int" if t.base == Base::Str => self.temp(one(Base::Int), format!("to_int({x}, {})", pos.line)),
            "double" if t.base == Base::Str => self.temp(one(Base::Double), format!("to_double({x}, {})", pos.line)),
            "int" => self.temp(one(Base::Int), format!("(long long){x}")),
            "double" => self.temp(one(Base::Double), format!("(double){x}")),
            "sqrt" => self.temp(one(Base::Double), format!("sqrt((double){x})")),
            "pow" => self.temp(one(Base::Double), format!("pow((double){x}, (double){y})")),
            "round" => self.temp(one(Base::Int), format!("h_round((double){x})")),
            "abs" => self.temp(t, format!("{x} < 0 ? -{x} : {x}")),
            "min" => self.temp(one(wide), format!("{x} < {y} ? {x} : {y}")),
            "max" => self.temp(one(wide), format!("{x} > {y} ? {x} : {y}")),
            _ => {
                if wide != Base::Int { self.error(pos, "random needs whole numbers", "for example random(1, 6)"); }
                self.temp(one(Base::Int), format!("h_random({x}, {y}, {})", pos.line))
            }
        })
    }

    fn declare(&mut self, name: &str, v: Var) {
        if self.scopes.last().unwrap().contains_key(name) {
            self.error(v.pos, format!("'{name}' is already declared here"), "use another name, or assign with  =");
        }
        self.scopes.last_mut().unwrap().insert(name.into(), v);
    }

    fn constant(e: &Expr, gen: &Gen) -> bool {
        match &e.kind {
            Kind::Int(_) | Kind::Num(_) | Kind::Str(_) | Kind::Char(_) | Kind::Bool(_) => true,
            Kind::Var(n) => gen.scopes.iter().rev().find_map(|s| s.get(n)).is_some_and(|v| v.mode == Mode::Const),
            Kind::Unary(_, x) => Self::constant(x, gen),
            Kind::Binary(_, a, b) => Self::constant(a, gen) && Self::constant(b, gen),
            _ => false,
        }
    }

    fn decl(&mut self, d: &Decl, global: bool) {
        let c = format!("v{}_{}", self.fresh(), d.name);
        let mut ty = Ty { base: d.ty.unwrap_or(Base::Unknown), array: d.array, list: d.list, dict: false };
        if d.mode == Mode::Const && (d.array || d.value.as_ref().is_some_and(|v| !Self::constant(v, self))) {
            self.error(d.pos, "a const needs a fixed single value", "use let or var instead");
        }
        if d.list && matches!(&d.value, Some(Expr { kind: Kind::Call(..), .. })) {
            let v = self.value(d.value.as_ref().unwrap(), ty);
            self.out += &format!("{} {c} = {v};\n", ctype(ty));
        } else if d.array {
            let items: &[Expr] = match &d.value {
                Some(Expr { kind: Kind::List(v), .. }) => v,
                None => &[],
                Some(v) => { self.error(v.pos, "an array needs a list", "write  {1, 2, 3}"); &[] }
            };
            let size = d.size.unwrap_or(items.len() as i64);
            if items.len() as i64 > size {
                self.error(d.pos, format!("'{}' has size {size} but {} values", d.name, items.len()), format!("write {}[{}] or remove values", d.name, items.len()));
            }
            if size > 100_000 { self.error(d.pos, "array is too large", "the limit is 100000 items"); }
            let mut values = vec![];
            let mut parts: Vec<(bool, String)> = vec![];
            for item in items {
                if let Kind::Split(v) = &item.kind {
                    if !d.list || !matches!(ty.base, Base::Str | Base::Unknown) { self.error(item.pos, "$name$ only works inside a list<string>", "write  list<string> names = {$name$}"); }
                    ty.base = Base::Str;
                    let v = self.value(v, one(Base::Str));
                    parts.push((true, v));
                    continue;
                }
                if ty.base == Base::Unknown {
                    let (v, t) = self.expr(item);
                    if t.array || t.base == Base::Void || special(t) { self.error(item.pos, "this cannot be an array item", "use single values"); }
                    ty.base = t.base;
                    parts.push((false, v));
                } else {
                    let v = self.value(item, one(ty.base));
                    parts.push((false, v));
                }
            }
            let split = parts.iter().any(|p| p.0);
            if !split { values = parts.iter().map(|p| p.1.clone()).collect(); }
            if ty.base == Base::Unknown && items.is_empty() { self.error(d.pos, "cannot tell the array's type", "write  int x[5]"); }
            let empty = if ty.base == Base::Str { "\"\"" } else { "0" };
            if values.is_empty() { values.push(empty.into()); }
            let slots = size.clamp(1, 100_000);
            if split {
                self.out += &format!("arr_string s_{c} = {{room(0, sizeof(char *)), 0, 0}};\narr_string *{c} = &s_{c};\n");
                for (is_split, v) in &parts {
                    if *is_split { self.out += &format!("split_into({c}, {v});\n"); }
                    else { self.out += &format!("arr_string_add({c}, {c}->len, {v}, {});\n", d.pos.line); }
                }
            } else if d.list {
                let t = ctype(one(ty.base));
                self.out += &format!("{t} d_{c}[{}];\n", values.len());
                for (i, v) in values.iter().enumerate() { if (i as i64) < size { self.out += &format!("d_{c}[{i}] = {v};\n"); } }
                let kind = format!("arr_{}", show(one(ty.base)));
                self.out += &format!("{kind} s_{c} = {{room({size}, sizeof({t})), {size}, {size}}};\nif ({size}) memcpy(s_{c}.d, d_{c}, {size} * sizeof({t}));\n{kind} *{c} = &s_{c};\n");
            } else {
            self.out += &format!("{} d_{c}[{slots}] = {{{}}};\n", ctype(one(ty.base)), values.join(", "));
            // unfilled string slots become empty text
            if ty.base == Base::Str {
                self.out += &format!("for (long long i = {}; i < {slots}; i++) d_{c}[i] = \"\";\n", items.len());
            }
            self.out += &format!("{} {c} = {{d_{c}, {}}};\n", ctype(ty), size.clamp(0, 100_000));
            }
        } else {
            if let Some(value) = &d.value {
                let v = match d.ty {
                    Some(b) => self.value(value, one(b)),
                    None => {
                        let (v, t) = self.expr(value);
                        if t.base == Base::Void { self.error(value.pos, "this function returns nothing", "call a function that returns a value"); }
                        ty = t;
                        v
                    }
                };
                if global { self.out += &format!("{c} = {v};\n"); } else { self.out += &format!("{} {c} = {v};\n", ctype(ty)); }
            }
        }
        self.declare(&d.name, Var { c, ty, mode: d.mode, pos: d.pos });
    }

    fn block(&mut self, stmts: &[Stmt]) {
        self.scopes.push(HashMap::new());
        for s in stmts { self.stmt(s); }
        self.scopes.pop();
    }

    fn stmt(&mut self, s: &Stmt) {
        match s {
            Stmt::Decl(d) => self.decl(d, false),
            Stmt::Method(target, action, index, value, pos) => {
                let Kind::Var(name) = &target.kind else { return };
                let Some((c, t, mode)) = self.lookup(name, target.pos) else { return };
                if t.dict || t.base == Base::Table {
                    if action != "remove" { self.error(*pos, format!("use  {name}[\"key\"] = value  to set it"), "only remove[...] is an action here"); return; }
                    if mode == Mode::Let || mode == Mode::Const { self.error(*pos, format!("'{name}' cannot be changed"), "declare it as dict or table"); }
                    let key = self.value(index, one(Base::Str));
                    self.out += &format!("map_remove({c}, {key}, {});\n", pos.line);
                    return;
                }
                if !t.list {
                    self.error(*pos, format!("'{action}' only works on a list, but '{name}' is {}", show(t)), "declare it as  list<type> name = {...}");
                    return;
                }
                if mode == Mode::Let || mode == Mode::Const { self.error(*pos, format!("'{name}' cannot be changed"), "declare it as list<type>"); }
                let i = self.value(index, one(Base::Int));
                let v = match value { Some(v) => format!(", {}", self.value(v, one(t.base))), None => String::new() };
                self.out += &format!("arr_{}_{action}({c}, {i}{v}, {});\n", show(one(t.base)), pos.line);
            }
            Stmt::Assign(target, value) => {
                let mut root = target;
                while let Kind::Field(x, _) | Kind::Index(x, _) = &root.kind { root = x; }
                let Kind::Var(rn) = &root.kind else { self.error(target.pos, "you cannot assign to this", "start with a variable"); return };
                let Some((rc, rt, mode)) = self.lookup(rn, root.pos) else { return };
                if let Kind::Field(..) = target.kind {
                    if mode == Mode::Let || mode == Mode::Const { self.error(target.pos, format!("'{rn}' cannot be changed"), "declare it with var or its struct type"); }
                    if let Some((c, t)) = self.place(target) { let v = self.value(value, t); self.out += &format!("{c} = {v};\n"); }
                    return;
                }
                if let Kind::Index(x, key) = &target.kind {
                    if matches!(x.kind, Kind::Var(_)) && (rt.dict || rt.base == Base::Table) {
                        if mode == Mode::Let || mode == Mode::Const { self.error(target.pos, format!("'{rn}' cannot be changed"), "declare it as dict or table"); }
                        let k = self.value(key, one(Base::Str));
                        let want = if rt.dict { rt.base } else { Base::Any };
                        let mut v = self.value(value, one(want));
                        if want != Base::Any { v = self.temp(one(Base::Any), format!("any_{}({v})", show(one(want)))).0; }
                        self.out += &format!("map_set({rc}, {k}, {v});\n");
                        return;
                    }
                }
                let (name, index) = match &target.kind {
                    Kind::Var(n) => (n, None),
                    Kind::Index(a, i) => match &a.kind { Kind::Var(n) => (n, Some(i)), _ => return },
                    _ => return,
                };
                let Some((c, t, mode)) = self.lookup(name, target.pos) else { return };
                if mode == Mode::Let || mode == Mode::Const {
                    self.error(target.pos, format!("'{name}' cannot be changed"), "declare it with var if it should change");
                }
                match index {
                    Some(i) => {
                        if !t.array { self.error(target.pos, format!("'{name}' is not an array"), "remove the [ ]"); return; }
                        let i = self.value(i, one(Base::Int));
                        let v = self.value(value, one(t.base));
                        self.out += &format!("{c}{0}d[at({i}, {c}{0}len, {1})] = {v};\n", dot(t), target.pos.line);
                    }
                    None => {
                        if t.array { self.error(target.pos, "a whole array cannot be replaced", "change one item: x[0] = ..."); return; }
                        let v = self.value(value, t);
                        self.out += &format!("{c} = {v};\n");
                    }
                }
            }
            Stmt::If(cond, a, b) => {
                let c = self.value(cond, one(Base::Bool));
                self.out += &format!("if ({c}) {{\n");
                self.block(a);
                self.out += "} else {\n";
                self.block(b);
                self.out += "}\n";
            }
            Stmt::While(cond, body) => {
                self.out += "while (1) {\n";
                let c = self.value(cond, one(Base::Bool));
                self.out += &format!("if (!{c}) break;\n");
                self.loops.push(None);
                self.block(body);
                self.loops.pop();
                self.out += "}\n";
            }
            Stmt::Loop(body) => {
                self.out += "while (1) {\n";
                self.loops.push(None);
                self.block(body);
                self.loops.pop();
                self.out += "}\n";
            }
            Stmt::For(cond, step, body) => {
                let label = format!("next{}", self.fresh());
                self.out += "while (1) {\n";
                let c = self.value(cond, one(Base::Bool));
                self.out += &format!("if (!{c}) break;\n");
                self.loops.push(Some(label.clone()));
                self.block(body);
                self.loops.pop();
                self.out += &format!("{label}:;\n");
                self.stmt(step);
                self.out += "}\n";
            }
            Stmt::Each(name, from, body, pos) => {
                if let Kind::Call(f, a) = &from.kind {
                    if f == "range" && !self.funcs.contains_key(f) {
                        if a.len() < 2 || a.len() > 3 { self.error(from.pos, "range needs a start and an end", "for example range(1, 10) or range(10, 0, -2)"); return; }
                        let v: Vec<String> = a.iter().map(|x| self.value(x, one(Base::Int))).collect();
                        let n = self.fresh();
                        let step = v.get(2).cloned().unwrap_or("1LL".into());
                        let c = format!("e{n}_{name}");
                        self.out += &format!("if (!{step}) stop(\"range step cannot be 0\", {});\nfor (long long i{n} = {}; {step} > 0 ? i{n} < {} : i{n} > {}; i{n} += {step}) {{\nlong long {c} = i{n};\n", pos.line, v[0], v[1], v[1]);
                        self.scopes.push(HashMap::new());
                        self.declare(name, Var { c, ty: one(Base::Int), mode: Mode::Let, pos: *pos });
                        self.loops.push(None);
                        self.block(body);
                        self.loops.pop();
                        self.scopes.pop();
                        self.out += "}\n";
                        return;
                    }
                }
                // for(x in reverse(name)) walks from the end without changing name
                let (from, back) = match &from.kind {
                    Kind::Call(f, a) if f == "reverse" && a.len() == 1 => (&a[0], true),
                    _ => (from, false),
                };
                let (mut v, t) = self.expr(from);
                if back && t == one(Base::Str) { v = self.temp(t, format!("reversed({v})")).0; }
                let text = t == one(Base::Str);
                let keys = t.dict || t.base == Base::Table;
                if !text && !keys && !t.array {
                    if t != UNKNOWN { self.error(from.pos, format!("cannot loop over {}", show(t)), "use a string, list or array"); }
                    return;
                }
                let n = self.fresh();
                let item = if text { one(Base::Char) } else if keys { one(Base::Str) } else { one(t.base) };
                let (length, get) = if keys { (format!("{v}->n"), format!("{v}->k[i{n}]")) } else if text { (format!("(long long)strlen({v})"), format!("{v}[i{n}]")) }
                    else if back { (format!("{v}{}len", dot(t)), format!("{v}{0}d[{v}{0}len - 1 - i{n}]", dot(t))) }
                    else { (format!("{v}{}len", dot(t)), format!("{v}{}d[i{n}]", dot(t))) };
                let c = format!("e{n}_{name}");
                self.out += &format!("for (long long i{n} = 0; i{n} < {length}; i{n}++) {{\n{} {c} = {get};\n", ctype(item));
                self.scopes.push(HashMap::new());
                self.declare(name, Var { c, ty: item, mode: Mode::Let, pos: *pos });
                self.loops.push(None);
                self.block(body);
                self.loops.pop();
                self.scopes.pop();
                self.out += "}\n";
            }
            Stmt::Jump(stop, pos) => match self.loops.last() {
                None => self.error(*pos, "break and continue only work inside a loop", "remove it"),
                Some(label) => self.out += &match (stop, label) {
                    (true, _) => "break;\n".into(),
                    (false, Some(l)) => format!("goto {l};\n"),
                    (false, None) => "continue;\n".into(),
                },
            },
            Stmt::Return(e, pos) => match (self.ret.unwrap(), e) {
                (t, None) if t.base == Base::Void => self.out += "return;\n",
                (t, Some(e)) if t.base != Base::Void => { let v = self.value(e, t); self.out += &format!("return {v};\n"); }
                (t, _) => self.error(*pos, format!("this function must return {}", show(t)), "add '-> type' to the function, or fix the return"),
            },
            Stmt::Print(e, newline, more) => {
                let (v, t) = self.expr(e);
                if t.dict {
                    self.out += &format!("print_dict({v});\n");
                    for x in more { self.out += "putchar(' ');\n"; self.stmt(&Stmt::Print(x.clone(), false, vec![])); }
                    if *newline { self.out += "putchar('\\n');\n"; }
                    return;
                }
                if let Base::Struct(i) = t.base {
                    self.out += &format!("print_s{i}({v});\n");
                    for x in more { self.out += "putchar(' ');\n"; self.stmt(&Stmt::Print(x.clone(), false, vec![])); }
                    if *newline { self.out += "putchar('\\n');\n"; }
                    return;
                }
                if t.base == Base::Table && !t.array {
                    let (name, at) = match more.as_slice() {
                        [] => ("simple".into(), e.pos),
                        [Expr { kind: Kind::Str(n), pos }] => (n.clone(), *pos),
                        _ => { self.error(e.pos, "a table takes one template name", "write  println(info, \"grid\")"); return; }
                    };
                    match ["simple", "double", "grid", "markdown", "plain"].iter().position(|x| *x == name) {
                        Some(n) => self.out += &format!("print_table({v}, {n});\n"),
                        None => match self.designs.iter().find(|d| d.0 == name) {
                            Some((_, p)) => self.out += &format!("print_box({v}, {});\n", p.iter().map(|x| cstr(x)).collect::<Vec<_>>().join(", ")),
                            None => self.error(at, format!("there is no table template '{name}'"), "use simple, double, grid, markdown, plain or your own design"),
                        },
                    }
                    return;
                }
                let format = |b: Base, v: &str, quoted: bool| match b {
                    Base::Int => format!("printf(\"%lld\", {v});\n"),
                    Base::Double => format!("printf(\"%.15g\", {v});\n"),
                    Base::Float => format!("printf(\"%.7g\", (double){v});\n"),
                    Base::Bool => format!("fputs({v} ? \"true\" : \"false\", stdout);\n"),
                    Base::Str => format!("printf(\"{}\", {v});\n", if quoted { "\\\"%s\\\"" } else { "%s" }),
                    Base::Char => format!("printf(\"{}\", {v});\n", if quoted { "'%c'" } else { "%c" }),
                    Base::Any => format!("print_any({v}, {quoted});\n"),
                    _ => String::new(),
                };
                if t.array {
                    let item = format!("{v}{}d[i]", dot(t));
                    self.out += &format!("putchar('{{');\nfor (long long i = 0; i < {v}{}len; i++) {{\nif (i) fputs(\", \", stdout);\n{}}}\nputchar('}}');\n", dot(t), format(t.base, &item, true));
                } else {
                    if t.base == Base::Void { self.error(e.pos, "there is nothing to print", "this function returns no value"); }
                    self.out += &format(t.base, &v, false);
                }
                for extra in more {
                    self.out += "putchar(' ');\n";
                    self.stmt(&Stmt::Print(extra.clone(), false, vec![]));
                }
                if *newline { self.out += "putchar('\\n');\n"; }
            }
            Stmt::Table(name, base, rows, pos) => {
                let c = format!("v{}_{name}", self.fresh());
                self.out += &format!("map *{c} = map_new();\n");
                for (label, e) in rows {
                    let mut v = self.value(e, one(*base));
                    if *base != Base::Any { v = self.temp(one(Base::Any), format!("any_{}({v})", show(one(*base)))).0; }
                    self.out += &format!("map_set({c}, {}, {v});\n", cstr(label));
                }
                self.declare(name, Var { c, ty: one(Base::Table), mode: Mode::Typed, pos: *pos });
            }
            Stmt::Dict(name, declared, rows, pos) => {
                let c = format!("v{}_{name}", self.fresh());
                let mut base = *declared;
                self.out += &format!("map *{c} = map_new();\n");
                for (key, value) in rows {
                    let k = self.value(key, one(Base::Str));
                    let v = match base {
                        Some(b) => self.value(value, one(b)),
                        None => {
                            let (v, t) = self.expr(value);
                            if t.array || special(t) || t.base == Base::Void { self.error(value.pos, "this cannot be a dict value", "use a single value"); return; }
                            base = Some(t.base);
                            v
                        }
                    };
                    let b = base.unwrap();
                    let v = if b == Base::Any || b == Base::Unknown { v } else { self.temp(one(Base::Any), format!("any_{}({v})", show(one(b)))).0 };
                    self.out += &format!("map_set({c}, {k}, {v});\n");
                }
                let Some(base) = base else { self.error(*pos, "cannot tell the dict's value type", "write  dict<int> name = {}"); return };
                self.declare(name, Var { c, ty: Ty { base, array: false, list: false, dict: true }, mode: Mode::Typed, pos: *pos });
            }
            Stmt::Call(e) => { self.expr(e); }
        }
    }

    fn program(&mut self, consts: &[Decl], funcs: &[Func]) {
        self.out = RUNTIME.into();
        for f in funcs {
            self.defaults.insert(f.name.clone(), f.params.iter().filter_map(|p| p.3.clone()).collect());
            let params = f.params.iter().map(|p| p.1).collect();
            if ["len", "find", "contains", "input", "reverse"].contains(&f.name.as_str()) || self.funcs.insert(f.name.clone(), (params, f.ret)).is_some() {
                self.error(f.pos, format!("function '{}' is already defined", f.name), "use another name");
            }
        }
        match funcs.iter().find(|f| f.name == "main") {
            None => self.error(Pos { line: 1, col: 1, file: 0 }, "there is no main function", "add  fn main { }"),
            Some(m) if !m.params.is_empty() || m.ret.base != Base::Void => self.error(m.pos, "main takes and returns nothing", "write  fn main { }"),
            _ => {}
        }
        if funcs.iter().any(|f| self.structs.iter().any(|x| x.0 == f.name)) {
            self.error(Pos { line: 1, col: 1, file: 0 }, "a function and a struct have the same name", "rename one of them");
        }
        for (i, (name, fields)) in self.structs.clone().iter().enumerate() {
            let body: String = fields.iter().map(|(f, b)| format!("{} f_{f};\n", ctype(one(*b)))).collect();
            let mut print = format!("static void print_s{i}(struct s{i} x) {{\nfputs(\"{name}{{\", stdout);\n");
            for (k, (f, b)) in fields.iter().enumerate() {
                print += &format!("fputs(\"{}{f}: \", stdout);\n", if k > 0 { ", " } else { "" });
                print += &match b { Base::Struct(j) => format!("print_s{j}(x.f_{f});\n"), b => format!("print_any(any_{}(x.f_{f}), false);\n", show(one(*b))) };
            }
            self.out += &format!("struct s{i} {{\n{body}}};\n{print}putchar('}}');\n}}\n");
        }
        // global constants: declare first, fill in at start-up
        self.scopes = vec![HashMap::new()];
        let before = std::mem::take(&mut self.out);
        let mut declarations = String::new();
        for d in consts {
            self.decl(d, true);
            if let Some(v) = self.scopes[0].get(&d.name) { declarations += &format!("static {} {};\n", ctype(v.ty), v.c); }
        }
        let setup = std::mem::replace(&mut self.out, before);
        self.out += &declarations;
        let header = |f: &Func| {
            let p: Vec<String> = f.params.iter().map(|(n, t, _, _)| format!("{} p_{n}", ctype(*t))).collect();
            format!("static {} fn_{}({})", ctype(f.ret), f.name, if p.is_empty() { "void".into() } else { p.join(", ") })
        };
        for f in funcs { self.out += &format!("{};\n", header(f)); }
        for f in funcs {
            fn breaks(s: &[Stmt]) -> bool {
                s.iter().any(|s| match s { Stmt::Jump(true, _) => true, Stmt::If(_, a, b) => breaks(a) || breaks(b), _ => false })
            }
            fn returns(s: &[Stmt]) -> bool {
                s.iter().any(|s| match s { Stmt::Return(..) => true, Stmt::If(_, a, b) => returns(a) && returns(b), Stmt::Loop(b) => !breaks(b), _ => false })
            }
            if f.ret.base != Base::Void && !returns(&f.body) {
                self.error(f.pos, format!("'{}' does not return a value on every path", f.name), "add a return at the end");
            }
            self.out += &format!("{} {{\n", header(f));
            self.ret = Some(f.ret);
            self.scopes.push(HashMap::new());
            for (n, t, pos, default) in &f.params {
                if let Some(d) = default { self.value(d, *t); }
                self.declare(n, Var { c: format!("p_{n}"), ty: *t, mode: Mode::Typed, pos: *pos });
            }
            self.block(&f.body);
            self.scopes.pop();
            self.out += "}\n";
        }
        self.out += &format!("int main(void) {{\nenable_color();\n{setup}fn_main();\nreturn 0;\n}}\n");
    }
}

// ---------------- Command line ----------------
// Reads a file and everything it imports into one list of tokens (imports first).
fn load(path: &Path, files: &mut Vec<(String, String)>, seen: &mut Vec<std::path::PathBuf>, errs: &mut Vec<Diag>) -> Option<Vec<Token>> {
    let text = fs::read_to_string(path).ok()?;
    seen.push(fs::canonicalize(path).ok()?);
    let id = files.len();
    files.push((path.display().to_string(), text.clone()));
    let before = errs.len();
    let mut tokens = lex(&text, errs);
    for e in &mut errs[before..] { e.pos.file = id; }
    for t in &mut tokens { t.pos.file = id; }
    let (mut imported, mut own, mut depth, mut i) = (vec![], vec![], 0, 0);
    while i < tokens.len() {
        let t = &tokens[i];
        if t.tok == Tok::Sym("{") { depth += 1; }
        if t.tok == Tok::Sym("}") { depth -= 1; }
        if depth == 0 && matches!(&t.tok, Tok::Ident(w) if w == "import") {
            if let Some(Token { tok: Tok::Str(name), pos }) = tokens.get(i + 1) {
                let file = path.parent().unwrap_or(Path::new("")).join(name);
                let done = fs::canonicalize(&file).is_ok_and(|f| seen.contains(&f));
                if !done {
                    match if name.ends_with(".horn") { load(&file, files, seen, errs) } else { None } {
                        Some(mut more) => { more.pop(); imported.append(&mut more); }
                        None => errs.push(Diag { pos: *pos, msg: format!("cannot import \"{name}\""), hint: "give a .horn file that exists, relative to this file".into() }),
                    }
                }
                i += 2;
                continue;
            }
        }
        own.push(t.clone());
        i += 1;
    }
    imported.append(&mut own);
    Some(imported)
}

fn report(kind: &str, list: &mut [Diag], files: &[(String, String)]) {
    list.sort_by_key(|d| (d.pos.file, d.pos.line, d.pos.col));
    for d in list.iter().take(20) {
        let (path, src) = &files[d.pos.file];
        let line = src.lines().nth(d.pos.line.saturating_sub(1)).unwrap_or("");
        let pad: String = line.chars().take(d.pos.col.saturating_sub(1)).map(|c| if c == '\t' { '\t' } else { ' ' }).collect();
        eprintln!("{kind}: {}\n  --> {path}:{}:{}\n   | {line}\n   | {pad}^\n  help: {}\n", d.msg, d.pos.line, d.pos.col, d.hint);
    }
}

fn compile(path: &str) -> Result<Option<String>, String> {
    let (mut files, mut seen, mut errs) = (vec![], vec![], vec![]);
    let tokens = load(Path::new(path), &mut files, &mut seen, &mut errs).ok_or(format!("cannot read {path}"))?;
    let structs = tokens.windows(2).filter_map(|w| match (&w[0].tok, &w[1].tok) {
        (Tok::Ident(a), Tok::Ident(n)) if a == "struct" => Some((n.clone(), vec![])),
        _ => None,
    }).collect();
    let mut p = Parser { t: tokens, i: 0, depth: 0, errs, tables: false, structs, designs: vec![] };
    let (consts, funcs) = p.program();
    let mut g = Gen::default();
    let mut errs = std::mem::take(&mut p.errs);
    if errs.is_empty() {
        g.structs = std::mem::take(&mut p.structs);
        g.designs = std::mem::take(&mut p.designs);
        g.program(&consts, &funcs);
        errs = std::mem::take(&mut g.errs);
    }
    if errs.is_empty() {
        return Ok(Some(g.out));
    }
    report("error", &mut errs, &files);
    eprintln!("{} error(s) found. Nothing was run.", errs.len());
    Ok(None)
}

const STARTER: &str = "fn main {\n    println(\"Hello from Horn\")\n}\n";

fn run(path: &str) -> Result<i32, String> {
    let source = Path::new(path);
    if source.extension().and_then(|e| e.to_str()) != Some("horn") { return Err("expected a .horn file".into()); }
    let Some(c_code) = compile(path)? else { return Ok(1) };
    let out = Path::new(".").join(source.parent().unwrap_or(Path::new(""))).join("out");
    fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    let stem = out.join(source.file_stem().unwrap());
    let (c_file, binary) = (stem.with_extension("c"), stem.with_extension(env::consts::EXE_EXTENSION));
    fs::write(&c_file, c_code).map_err(|e| e.to_string())?;
    // Use CC if set, else a compiler shipped next to horn, else one installed on this computer.
    let here = env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf));
    let bundled = here.and_then(|d| ["tcc/tcc.exe", "mingw64/bin/gcc.exe"].iter().map(|x| d.join(x)).find(|p| p.exists()));
    let cc = env::var("CC").ok()
        .or_else(|| bundled.map(|p| p.display().to_string()))
        .or_else(|| ["gcc", "clang", "cc", "tcc"].into_iter().find(|c| Command::new(c).arg(if *c == "tcc" { "-v" } else { "--version" }).output().is_ok()).map(String::from))
        .ok_or("no C compiler found. Install GCC, Clang or TCC")?;
    let name = Path::new(&cc).file_stem().and_then(|n| n.to_str()).unwrap_or("");
    let mut command = Command::new(&cc);
    // TCC does not understand the optimization options
    if name == "tcc" { command.arg("-w"); } else { command.args(["-O3", "-fwrapv", "-w"]); }
    if cfg!(windows) && name.ends_with("gcc") { command.arg("-static"); }
    command.arg("-o").arg(&binary).arg(&c_file);
    if !cfg!(windows) { command.arg("-lm"); }
    let status = command.status().map_err(|e| format!("cannot start the C compiler '{cc}': {e}"))?;
    if !status.success() { return Err("the C compiler failed".into()); }
    Ok(Command::new(&binary).status().map_err(|e| e.to_string())?.code().unwrap_or(1))
}

fn build(name: &str) -> Result<i32, String> {
    let dir = Path::new(name);
    fs::create_dir_all(dir.join("out")).map_err(|e| e.to_string())?;
    let file = dir.join("file.horn");
    if !file.exists() { fs::write(file, STARTER).map_err(|e| e.to_string())?; }
    println!("Project ready.\n  cd {name}\n  horn run file.horn");
    Ok(0)
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args.as_slice() {
        ["build"] => build("horn_project"),
        ["build", name] => build(name),
        ["run", file] => run(file),
        _ => Err("usage:\n  horn build [name]\n  horn run <file.horn>".into()),
    };
    match result {
        Ok(code) => std::process::exit(code),
        Err(m) => { eprintln!("error: {m}"); std::process::exit(1) }
    }
}
