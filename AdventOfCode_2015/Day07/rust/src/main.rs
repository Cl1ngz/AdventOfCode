use anyhow::{Context, Result, bail};
use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader},
    path::Path,
};

#[derive(Debug)]
enum Operand {
    Wire(String),
    Number(u16),
}

#[derive(Debug)]
enum Recipe {
    Direct(Operand),
    Not(Operand),
    And(Operand, Operand),
    Or(Operand, Operand),
    Lshift(Operand, Operand),
    Rshift(Operand, Operand),
}

fn parse_operand(s: &str) -> Operand {
    match s.parse::<u16>() {
        Ok(n) => Operand::Number(n),
        Err(_) => Operand::Wire(s.to_string()),
    }
}

fn parse_recipe(s: &str) -> Result<Recipe> {
    let parts: Vec<&str> = s.split_whitespace().collect();
    Ok(match parts.as_slice() {
        [op] => Recipe::Direct(parse_operand(op)),
        ["NOT", op] => Recipe::Not(parse_operand(op)),
        [op1, "AND", op2] => Recipe::And(parse_operand(op1), parse_operand(op2)),
        [op1, "OR", op2] => Recipe::Or(parse_operand(op1), parse_operand(op2)),
        [op1, "LSHIFT", op2] => Recipe::Lshift(parse_operand(op1), parse_operand(op2)),
        [op1, "RSHIFT", op2] => Recipe::Rshift(parse_operand(op1), parse_operand(op2)),
        _ => bail!("invalid recipe: {s}"),
    })
}

fn eval_operand(
    op: &Operand,
    circuit: &HashMap<String, Recipe>,
    cache: &mut HashMap<String, u16>,
) -> u16 {
    match op {
        Operand::Number(n) => *n,
        Operand::Wire(name) => eval_wire(name, circuit, cache),
    }
}

fn eval_wire(
    name: &str,
    circuit: &HashMap<String, Recipe>,
    cache: &mut HashMap<String, u16>,
) -> u16 {
    if let Some(&v) = cache.get(name) {
        return v;
    }

    let result = match &circuit[name] {
        Recipe::Direct(a) => eval_operand(a, circuit, cache),
        Recipe::Not(a) => !eval_operand(a, circuit, cache),
        Recipe::And(a, b) => eval_operand(a, circuit, cache) & eval_operand(b, circuit, cache),
        Recipe::Or(a, b) => eval_operand(a, circuit, cache) | eval_operand(b, circuit, cache),
        Recipe::Lshift(a, b) => eval_operand(a, circuit, cache) << eval_operand(b, circuit, cache),
        Recipe::Rshift(a, b) => eval_operand(a, circuit, cache) >> eval_operand(b, circuit, cache),
    };

    cache.insert(name.to_string(), result);
    result
}

fn main() -> Result<()> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../input.txt");
    let file = File::open(&path).with_context(|| format!("opening {}", path.display()))?;
    let reader = BufReader::new(file);

    let mut circuit: HashMap<String, Recipe> = HashMap::new();
    for line in reader.lines() {
        let line = line?;
        let (l, r) = line
            .split_once(" -> ")
            .with_context(|| format!("parsing {}", line))?;

        let recipe = parse_recipe(l)?;
        circuit.insert(r.to_string(), recipe);
    }
    // println!("Circuit: {:#?}", circuit);

    let mut cache: HashMap<String, u16> = HashMap::new();
    let a_value = eval_wire("a", &circuit, &mut cache);
    println!("Part1: {}", a_value);
    circuit.insert("b".to_string(), Recipe::Direct(Operand::Number(a_value)));
    cache.clear();
    let a_value = eval_wire("a", &circuit, &mut cache);
    println!("Part1: {}", a_value);

    Ok(())
}

// ---------------------------------------------------------------------------
// Error handelign lesson
//
// let text = fs::read_to_string("x")?;
// same as this shit
// let text = match fs::read_to_string("x") {
//     Ok(v) => v,
//     Err(e) => return Err(From::from(e)),
// };
// use std::{
//     fs::File,
//     io::{BufRead, BufReader},
//     path::Path,
// };
//
// #[allow(dead_code)]
// #[derive(Debug)]
// enum MyError {
//     Io(std::io::Error),
// }
//
// impl From<std::io::Error> for MyError {
//     fn from(e: std::io::Error) -> Self {
//         MyError::Io(e)
//     }
// }
//
// type Result<T> = std::result::Result<T, MyError>;
//
// fn main() -> Result<()> {
//     let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../input.txt");
//     let file = File::open(&path)?;
//
//     for line in BufReader::new(file).lines() {
//         let line = line?;
//         println!("{line}");
//     }
//
//     Ok(())
// }
