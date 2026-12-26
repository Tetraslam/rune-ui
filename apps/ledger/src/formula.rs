//! A bounded expression compiler and memoized dependency walk. No UI state.
#![forbid(unsafe_code)]
pub const COLS: usize = 6;
pub const ROWS: usize = 16;
pub const SIZE: usize = ROWS * COLS;
pub fn address(i: usize) -> String {
    format!("{}{}", (b'A' + (i % COLS) as u8) as char, i / COLS + 1)
}
pub fn rect(a: usize, b: usize) -> impl Iterator<Item = usize> {
    let (x, y) = (a % COLS, b % COLS);
    (a.min(b) / COLS..=a.max(b) / COLS)
        .flat_map(move |r| (x.min(y)..=x.max(y)).map(move |c| r * COLS + c))
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Format {
    Currency,
    Percent,
    Integer,
    Decimal,
}
impl Format {
    pub fn show(self, n: f64) -> String {
        let (prefix, n, places, suffix) = match self {
            Self::Currency => (
                "$",
                n,
                if n.abs() < 100. && n.fract().abs() > 0.00001 {
                    2
                } else {
                    0
                },
                "",
            ),
            Self::Percent => ("", n * 100., 1, "%"),
            Self::Integer => ("", n, 0, ""),
            Self::Decimal => ("", n, 1, ""),
        };
        if !n.is_finite() {
            return "#NUM!".into();
        }
        let digits = format!("{:.*}", places, n.abs());
        let end = digits.find('.').unwrap_or(digits.len());
        let mut out = String::new();
        if n < 0. && digits.bytes().any(|b| matches!(b, b'1'..=b'9')) {
            out.push('-')
        }
        out.push_str(prefix);
        for (i, c) in digits.chars().enumerate() {
            if i > 0 && i < end && (end - i).is_multiple_of(3) {
                out.push(',')
            }
            out.push(c)
        }
        out.push_str(suffix);
        out
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Number(f64),
    Text(String),
    Error(&'static str),
}
impl Value {
    pub fn display(&self, f: Format) -> String {
        match self {
            Self::Number(n) => f.show(*n),
            Self::Text(s) => s.clone(),
            Self::Error(e) => e.to_string(),
        }
    }
    pub fn number(&self) -> Option<f64> {
        if let Self::Number(n) = self {
            Some(*n)
        } else {
            None
        }
    }
}
const REF: &str = "#REF!";
const BAD: &str = "#VALUE!";
type Res<T> = Result<T, &'static str>;
enum Op {
    Num(f64),
    Cell(usize),
    Binary(u8),
    Aggregate(String, usize),
}
struct Parser<'a> {
    tail: &'a str,
    ops: Vec<Op>,
}
impl Parser<'_> {
    fn peek(&mut self) -> u8 {
        self.tail = self.tail.trim_start();
        self.tail.bytes().next().unwrap_or_default()
    }
    fn take(&mut self, c: u8) -> bool {
        if self.peek() != c {
            return false;
        }
        self.tail = &self.tail[1..];
        true
    }
    fn word(&mut self, pred: impl Fn(u8) -> bool) -> String {
        let n = self.tail.bytes().take_while(|&b| pred(b)).count();
        let (w, t) = self.tail.split_at(n);
        self.tail = t;
        w.to_ascii_uppercase()
    }
    fn reference(&mut self, name: &str) -> Res<usize> {
        let r = self
            .word(|b| b.is_ascii_digit())
            .parse::<usize>()
            .map_err(|_| REF)?;
        if name.len() != 1 || !(1..=ROWS).contains(&r) || !matches!(name.as_bytes()[0], b'A'..=b'F')
        {
            return Err(REF);
        }
        Ok((r - 1) * COLS + (name.as_bytes()[0] - b'A') as usize)
    }
    fn expr(&mut self, min: u8, depth: u8) -> Res<()> {
        if depth > 48 || self.ops.len() > 2048 {
            return Err(BAD);
        }
        match self.peek() {
            b'0'..=b'9' | b'.' => {
                let n = self
                    .word(|b| b.is_ascii_digit() || b == b'.')
                    .parse()
                    .map_err(|_| BAD)?;
                self.ops.push(Op::Num(n))
            }
            b'+' | b'-' => {
                let sign = if self.take(b'-') {
                    -1.
                } else {
                    self.take(b'+');
                    1.
                };
                self.ops.push(Op::Num(sign));
                self.expr(3, depth + 1)?;
                self.ops.push(Op::Binary(b'*'))
            }
            b'(' => {
                self.take(b'(');
                self.expr(0, depth + 1)?;
                if !self.take(b')') {
                    return Err(BAD);
                }
            }
            b if b.is_ascii_alphabetic() => {
                let name = self.word(|b| b.is_ascii_alphabetic());
                if self.take(b'(') {
                    let mut n = 0;
                    loop {
                        let start = self.ops.len();
                        self.expr(0, depth + 1)?;
                        if self.take(b':') {
                            let Some(Op::Cell(a)) = self.ops.pop() else {
                                return Err(REF);
                            };
                            if self.ops.len() != start {
                                return Err(BAD);
                            }
                            self.peek();
                            let c = self.word(|b| b.is_ascii_alphabetic());
                            let b = self.reference(&c)?;
                            for i in rect(a, b) {
                                self.ops.push(Op::Cell(i));
                                n += 1
                            }
                        } else {
                            n += 1
                        }
                        if self.take(b')') {
                            break;
                        }
                        if !self.take(b',') {
                            return Err(BAD);
                        }
                    }
                    self.ops.push(Op::Aggregate(name, n));
                } else {
                    let i = self.reference(&name)?;
                    self.ops.push(Op::Cell(i))
                }
            }
            _ => return Err(BAD),
        }
        loop {
            let op = self.peek();
            let prec = match op {
                b'+' | b'-' => 1,
                b'*' | b'/' => 2,
                _ => break,
            };
            if prec < min {
                break;
            }
            self.take(op);
            self.expr(prec + 1, depth + 1)?;
            self.ops.push(Op::Binary(op))
        }
        Ok(())
    }
}
/// Reuse the compiler's expanded range operands, even in an unfinished draft.
pub(crate) fn precedents(raw: &str) -> [bool; SIZE] {
    let mut cells = [false; SIZE];
    if let Some(tail) = raw.trim_start().strip_prefix('=') {
        let mut parser = Parser { tail, ops: vec![] };
        let _partial = parser.expr(0, 0);
        for op in parser.ops {
            if let Op::Cell(i) = op {
                cells[i] = true;
            }
        }
    }
    cells
}
fn compile(raw: &str) -> Res<Vec<Op>> {
    let mut p = Parser {
        tail: raw,
        ops: vec![],
    };
    p.expr(0, 0)?;
    if p.tail.trim().is_empty() {
        Ok(p.ops)
    } else {
        Err(BAD)
    }
}
fn finite(x: f64) -> Res<f64> {
    x.is_finite().then_some(x).ok_or("#NUM!")
}
struct Graph<'a> {
    cells: &'a [String],
    memo: Vec<Option<Value>>,
}
impl Graph<'_> {
    fn cell(&mut self, i: usize) -> Value {
        if let Some(v) = &self.memo[i] {
            return v.clone();
        }
        // A second visit before we replace this marker is a back edge. Completed
        // dependencies are memoized, so overlapping ranges evaluate each cell once.
        self.memo[i] = Some(Value::Error("#CYCLE!"));
        let raw = self.cells[i].trim();
        let v = if let Some(expr) = raw.strip_prefix('=') {
            compile(expr)
                .and_then(|ops| self.run(ops))
                .unwrap_or_else(Value::Error)
        } else if let Ok(n) = raw.parse() {
            finite(n).map(Value::Number).unwrap_or_else(Value::Error)
        } else {
            Value::Text(raw.into())
        };
        self.memo[i] = Some(v.clone());
        v
    }
    fn run(&mut self, ops: Vec<Op>) -> Res<Value> {
        let mut stack = Vec::new();
        for op in ops {
            let v = match op {
                Op::Num(x) => Value::Number(finite(x)?),
                Op::Cell(i) => {
                    if i >= self.cells.len() {
                        return Err(REF);
                    }
                    match self.cell(i) {
                        Value::Error(e) => return Err(e),
                        v => v,
                    }
                }
                Op::Binary(op) => {
                    let mut pop = || stack.pop().and_then(|v: Value| v.number()).ok_or(BAD);
                    let b = pop()?;
                    let a = pop()?;
                    Value::Number(finite(match op {
                        b'+' => a + b,
                        b'-' => a - b,
                        b'*' => a * b,
                        _ if b == 0. => return Err("#DIV/0!"),
                        _ => a / b,
                    })?)
                }
                Op::Aggregate(name, n) => {
                    let values = stack
                        .drain(stack.len() - n..)
                        .filter_map(|v| v.number())
                        .collect::<Vec<_>>();
                    let sum = values.iter().sum::<f64>();
                    Value::Number(finite(match name.as_str() {
                        "SUM" => sum,
                        "COUNT" => values.len() as f64,
                        "AVG" if values.is_empty() => return Err("#DIV/0!"),
                        "AVG" => sum / values.len() as f64,
                        "MIN" => values.into_iter().reduce(f64::min).unwrap_or_default(),
                        "MAX" => values.into_iter().reduce(f64::max).unwrap_or_default(),
                        _ => return Err("#NAME?"),
                    })?)
                }
            };
            stack.push(v)
        }
        stack.pop().ok_or(BAD)
    }
}
pub fn evaluate(cells: &[String]) -> Vec<Value> {
    let mut g = Graph {
        cells,
        memo: vec![None; cells.len()],
    };
    (0..cells.len()).map(|i| g.cell(i)).collect()
}
