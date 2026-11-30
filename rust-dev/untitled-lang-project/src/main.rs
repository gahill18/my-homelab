mod compiler;
mod constructor;
mod parser;

fn main() {
    let tokens = parser::tokens_from_str(&"Hello world!");
    println!("{:?}", tokens);
}
