use std::fs::File;
use std::io;
use std::io::prelude::*;

pub type Token = char;

pub fn tokens_from_str(text: &str) -> Vec<Token> {
    let mut tokens: Vec<Token> = String::from(text).chars().collect();
    tokens.retain(|&x| x != ' ');
    return tokens;
}

pub fn tokens_from_file(file: File) -> Vec<Token> {
    let mut tokens: Vec<Token> = Vec::new();
    todo!("Implement tokens_from_file()");
    return tokens;
}
