use std::{
    fs::{self},
    path::Path,
};

use crate::{
    commands::AppError,
    utils::color_utils::{color_to_hex, ColorType},
};

/// In Rust, a file doesn’t become a module just by existing. You have to declare it with mod in its parent, then import it with use.
/// 1. Declare module in crate root (lib)
/// 2. Declare submodules  (this file)
/// 3. Use it elsewhere with "crate::" (véase commands.rs)
pub mod buildings;
pub mod colors;
pub mod cultures;
pub mod districts;
pub mod doctrine_parameters;
pub mod dynasty_perks;
pub mod government_flags;
pub mod holdings;
pub mod innovation_parameters;
pub mod localization;
pub mod pillar_parameters;
pub mod script_values;
pub mod tenet_parameters;
pub mod terrains;
pub mod traditions;

// &Path to PathBuf = &str to String = &[T] to Vec<T>
// (&Path is general-purpose default, PathBuf only when needs ownership)
fn process_path<F, C>(process_file: &F, collection: &mut C, dir: &Path) -> Result<(), AppError>
where
    F: Fn(&mut C, &Path) -> Result<(), AppError>,
{
    if dir.is_file() {
        if dir
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("txt") || e.eq_ignore_ascii_case("yml"))
        {
            process_file(collection, &dir)?;
        } else {
            println!("Ignored file: {:?}", dir.file_name().unwrap_or_default());
        }
    } else {
        for dir_entry in dir.read_dir()? {
            process_path(process_file, collection, &dir_entry?.path())?;
        }
    }
    Ok(())
}

fn get_table_placeholders(size: usize) -> String{
    vec!["?"; size].join(", ")
}

fn jomini_parser(filepath: &Path) -> Vec<JominiNode> {
    let tokens = tokenize(&fs::read_to_string(filepath).expect("Error al leer el archivo"));
    let (nodes, _) = parse_block(&tokens, 0);
    nodes
}

const OPERATORS: [&str; 7] = ["=", ">", "<", ">=", "<=", "!=", "?="];

// Rust no permite recursividad https://doc.rust-lang.org/error_codes/E0072.html

// derive generates trait implementations
// Debug lets you print the value with {:?} (or {:#?} for pretty-printed multi-line output) and use dbg!
// Clone gives you a .clone() method that makes a deep, independent copy
// PartialEq gives you == and !=, comparing field by field
#[derive(Debug, Clone, PartialEq)]
struct JominiNode {
    pub key: String,
    pub operator: String,
    pub value: JominiValue,
}

/**
 * A JominiNode might have a string or a list of JominiNodes as value
 */
#[derive(Debug, Clone, PartialEq)]
enum JominiValue {
    Scalar(String),
    Block(Vec<JominiNode>),
}

/**
 * Returns the value of the node as Scalar (String).
 * If other, returns an empty string.
 */
fn get_scalar_value(node: &JominiNode) -> String {
    return match &node.value {
        JominiValue::Scalar(node) => node.clone(),
        _ => String::new(),
    };
}

/**
 * Returns the value of the node as Block (Vector of JominiNode).
 * If other, returns an empty vector.
 */
fn get_block_value(node: &JominiNode) -> Vec<JominiNode> {
    return match &node.value {
        JominiValue::Block(b) => b.clone(),
        _ => Vec::new(),
    };
}

/**
 * Devuelve el Value del JominiNode con la key dada
 * sabiendo que este es de tipo Scalar(String).
 */
fn get_child_value_string(nodes: &Vec<JominiNode>, child_key: &str) -> Option<String> {
    nodes
        .iter()
        .find(|c| c.key == child_key)
        .map(get_scalar_value)
}

/**
 * Devuelve el Value del JominiNode con la key dada
 * sabiendo que este es de tipo Block(Vector).
 */
fn get_child_value_block(nodes: &Vec<JominiNode>, child_key: &str) -> Option<Vec<JominiNode>> {
    nodes
        .iter()
        .find(|c| c.key == child_key)
        .map(get_block_value)
}

fn get_color_value(value: &JominiValue) -> Result<String, AppError> {
    // todo examples:
    // color = akan (text)
    // color = { 61 109 56 }
    // color = { 0.5 0.5 0.1 }
    // color = { hsv = { 0.6 0.5 0.7 } }    (as parsed)
    match value {
        JominiValue::Block(og_color_vec) => {
            // rgb directly
            if og_color_vec.iter().count() > 1 {
                let r: f32 = og_color_vec.get(0).unwrap().key.parse()?;
                let g: f32 = og_color_vec.get(1).unwrap().key.parse()?;
                let b: f32 = og_color_vec.get(2).unwrap().key.parse()?;
                Ok(color_to_hex(r, g, b, ColorType::RGB))
            }
            // hsv/rgb
            else {
                let og_color = og_color_vec.get(0).unwrap();
                let og_color_values = get_block_value(og_color);
                let a: f32 = og_color_values.get(0).unwrap().key.parse()?;
                let b: f32 = og_color_values.get(1).unwrap().key.parse()?;
                let c: f32 = og_color_values.get(2).unwrap().key.parse()?;
                match og_color.key.as_str() {
                    "rgb" => Ok(color_to_hex(a, b, c, ColorType::RGB)),
                    "hsv" => Ok(color_to_hex(a, b, c, ColorType::HSV)),
                    "hsv360" => Ok(color_to_hex(a, b, c, ColorType::HSV360)),
                    _ => Err(AppError::Other(format!(
                        "Key de color desconodida {}",
                        og_color.key
                    ))),
                }
            }
        }
        JominiValue::Scalar(og_color) => Ok(og_color.to_string()),
    }
}

/// Strips comments and whitespace and tokenizes the file:
/// keys, values, operators (`=`, `<`, `>`, `<=`, `>=`, `!=`, `?=`) and `{` / `}`.
fn tokenize(file_data: &str) -> Vec<String> {
    let file_data = file_data.trim_start_matches('\u{feff}'); // Eliminando el inicio de file del BOM
    let mut tokens: Vec<String> = Vec::new();

    // Por cada línea
    for line in file_data.lines() {
        // Strip comments from # to the end of the line
        let line: &str = match line.find('#') {
            Some(i) => &line[..i], // with comment, slices and returns the stripped line
            None => line,          // without comment, returns the line as-is
        };

        let mut i = 0;

        let chars: Vec<char> = line.chars().collect();
        let mut word = String::new(); // puede ser KEY o VALUE

        /// Pushes the pending word (if any) as a token
        fn flush(word: &mut String, tokens: &mut Vec<String>) {
            if !word.is_empty() {
                tokens.push(std::mem::take(word));
            }
        }

        while i < chars.len() {
            let c = chars[i];
            let next = chars.get(i + 1).copied();

            // Por cada caracter de la línea (match es un switch aquí)
            match c {
                // si el word empieza por '@' puede ser una key (sin espacios, se trata normal)
                // o una operación matemática (entre @[ y ], necesita guardar los espacios),
                // así que si es whitespace y el word no es una operación matemática,
                // o lo es y ya se ha guardado completamente,
                // descarta el espacio e inserta los caracteres que tenía guardados
                c if c.is_whitespace()
                    && (!word.starts_with("@[")
                        || (word.starts_with("@[") && word.ends_with("]"))) =>
                {
                    flush(&mut word, &mut tokens)
                }

                // si es {, } o =
                // inserta los caracteres que tenía guardados
                // e inserta además el nuevo
                '{' | '}' | '=' => {
                    flush(&mut word, &mut tokens);
                    tokens.push(c.to_string());
                }

                // si es `<`, `>` or `<=`, `>=`
                // inserta los caracteres que tenía guardados,
                // comprueba que el siguiente caracter sea o no un "=",
                // y si no lo es inserta el caracter actual,
                // y si lo es, inserta el caracter actual seguido por =
                '<' | '>' => {
                    flush(&mut word, &mut tokens);
                    if next == Some('=') {
                        tokens.push(format!("{c}="));
                        i += 1;
                    } else {
                        tokens.push(c.to_string());
                    }
                }

                // si es `!` o `?`
                // comprueba que el siguiente sea = (dado que ! o ? por sí solos no son operadores)
                // y si lo es, inserta los caracteres que tenía guardados
                // y el caracter actual seguido por =
                '!' | '?' if next == Some('=') => {
                    flush(&mut word, &mut tokens);
                    tokens.push(format!("{c}="));
                    i += 1;
                }

                // si el caracter es cualquier otra cosa
                // lo guarda en los caracteres que tiene guardados
                _ => word.push(c),
            }
            i += 1;
        }
        // cuando no quedan más caracteres, simplemente guarda los que tenía guardados
        flush(&mut word, &mut tokens);
    }

    tokens
}

/// Fills the nodes recursively.
/// Returns the nodes and the position of the next token to read.
fn parse_block(tokens: &[String], mut pos: usize) -> (Vec<JominiNode>, usize) {
    let mut nodes = Vec::new();

    while pos < tokens.len() {
        let token = &tokens[pos];

        // If the token is the end of a node, it jumps over it
        if token == "}" {
            return (nodes, pos + 1);
        }

        // First token in the file is *always* a KEY, never a {
        let key = token;
        let is_operator = tokens
            .get(pos + 1)
            .is_some_and(|op| OPERATORS.contains(&op.as_str()));

        // If the token next to the actual one is not an OPERATOR
        // inserts it with empty operator and value
        if !is_operator {
            nodes.push(JominiNode {
                key: key.clone(),
                operator: String::new(),
                value: JominiValue::Scalar(String::new()),
            });
            pos += 1;
            continue;
        }

        let operator = tokens[pos + 1].clone();

        // CAMBIO EN RUST!!! Si por lo que sea el VALUE no es { ni string (o sea, está vacío)
        // Rust no tiene undefined como TS, así que hay que explicitarle que devuelva un string vacío
        let next = tokens.get(pos + 2).map(String::as_str).unwrap_or("");

        // If the token next to the actual IS an OPERATOR (the token is a KEY)
        // takes the next token to the OPERATOR, which is either a {, HSV or a VALUE
        match next {
            "hsv" | "rgb" | "hsv360" => {
                // colors have the formats of: "hsv {0.0 0.0 0.0 ...}" or "rgb { 225 35 40 }"
                // pos = token = key = KEY
                // pos+1 = OPERATOR
                // pos+2 = next = hsv/rgb
                // pos+3 = {
                // pos+x = } (included!)
                let mut color_last_pos = pos + 3; // smaller key
                loop {
                    color_last_pos += 1;
                    if tokens[color_last_pos] == "}" {
                        break;
                    }
                }

                let mut color_block = Vec::new();
                let colors = &tokens[pos + 4..color_last_pos];
                for color in colors {
                    color_block.push(JominiNode {
                        key: color.to_string(),
                        operator: "=".to_string(),
                        value: JominiValue::Scalar(String::new()),
                    });
                }
                /*
                 * es como si esto fuese
                 *  color = {
                 *      hsv = {
                 *          1 = ""
                 *          0.5 = ""
                 *          0.2 = ""
                 *      }
                 *  }
                 */
                nodes.push(JominiNode {
                    key: key.clone(),
                    operator,
                    value: JominiValue::Block(vec![JominiNode {
                        key: next.to_string(),
                        operator: "=".to_string(),
                        value: JominiValue::Block(color_block),
                    }]),
                });
                pos = color_last_pos + 1;
            }
            "{" => {
                let (children, new_pos) = parse_block(tokens, pos + 3);
                nodes.push(JominiNode {
                    key: key.clone(),
                    operator,
                    value: JominiValue::Block(children),
                });
                pos = new_pos;
            }
            _ => {
                nodes.push(JominiNode {
                    key: key.clone(),
                    operator,
                    value: JominiValue::Scalar(next.to_string()),
                });
                pos += 3;
            }
        }
    }

    (nodes, pos)
}
