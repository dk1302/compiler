use regex::Regex;
use std::env::{self, Args};
use std::fs::File;
use std::io::prelude::*;
use std::io::{BufReader, BufWriter, Result, Write};
use strum::Display;

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    let input_file = File::open(&args[1])?;
    let mut buf_reader = BufReader::new(input_file);
    let mut contents = String::new();
    buf_reader.read_to_string(&mut contents)?;

    let syntax = r"\{|\}|\(|\)|;|";
    let types = r"int|";
    let key_words = r"return|";
    let gap = r"\n| |";
    let integer = r"[0-9]+|";
    let id = r"[a-zA-Z]\w*";
    let tokens = Token::new(syntax, types, key_words, gap, integer, id);

    let pattern = Regex::new(&tokens.combined).unwrap();

    let _results: Vec<_> = pattern
        .find_iter(&contents)
        .map(|token| token.as_str())
        .collect();

    let mut program = AstComponent::new(ComponentType::Program, String::new(), 0);
    program.gap_buffer(&_results);
    program.add_child(parse_function(&_results, program.token_position, &tokens));
    println!("{}", program.error_msg);
    program.print_children(&program);

    let output_file = File::create("assembly.s")?;
    let mut assembly = BufWriter::new(output_file);
    write_assembly(&program, &tokens, &mut assembly);

    Ok(())
}

struct Token<'a> {
    id: &'a str,
    types: &'a str,
    key_words: &'a str,
    combined: String,
}

impl<'a> Token<'a> {
    fn new(
        syntax: &'a str,
        types: &'a str,
        key_words: &'a str,
        gap: &'a str,
        integer: &'a str,
        id: &'a str,
    ) -> Token<'a> {
        Token {
            id,
            types,
            key_words,
            combined: format!(r"{}{}{}{}{}{}", syntax, types, key_words, gap, integer, id),
        }
    }
}

#[derive(Debug, Display)]
enum ComponentType {
    Statement,
    Variable,
    Conditional,
    Loop,
    Function,
    Expression,
    Operator,
    Program,
    FuncBody,
}

struct AstComponent {
    data: String,
    children: Vec<AstComponent>,
    token_position: usize,
    status: bool,
    error_msg: String,
    component_type: ComponentType,
}

impl AstComponent {
    fn new(component_type: ComponentType, data: String, token_position: usize) -> AstComponent {
        AstComponent {
            data,
            children: Vec::new(),
            token_position,
            status: true,
            error_msg: String::from("All Good!"),
            component_type,
        }
    }

    fn add_child(&mut self, child: AstComponent) -> () {
        self.token_position = child.token_position;
        self.status = child.status;
        self.error_msg = format!("{}", child.error_msg);
        self.children.push(child);
    }

    fn print_children(&self, node: &AstComponent) -> () {
        println!("{} {} -> ", node.component_type, node.data);

        for child in &node.children {
            println!("{} {} ", child.component_type, child.data);
            println!("\n");
        }

        for child in &node.children {
            self.print_children(child);
        }
    }

    fn gap_buffer(&mut self, results: &Vec<&str>) {
        while results[self.token_position] == "\n" || results[self.token_position] == " " {
            self.token_position += 1;
        }
    }

    fn next_token(&mut self) {
        self.token_position += 1;
    }

    fn add_data(&mut self, results: &Vec<&str>) {
        self.data.push_str(results[self.token_position]);
    }
}

fn parse_function<'a>(
    results: &'a Vec<&str>,
    token_position: usize,
    tokens: &'a Token,
) -> AstComponent {
    let mut function = AstComponent::new(ComponentType::Function, String::new(), token_position);

    // Check if function type is valid, continues if so

    if results[function.token_position] != "int" {
        function.status = false;
        function.error_msg = String::from("Function type is invalid!");
        return function;
    }

    function.next_token();

    function.gap_buffer(results);

    //Checks if function id is valid

    let id_pattern = Regex::new(tokens.id).unwrap();

    if !id_pattern.is_match(results[function.token_position]) {
        function.status = false;
        function.error_msg = String::from("Function id is invalid!");
        return function;
    }

    function.add_data(results);

    function.next_token();

    function.gap_buffer(results);

    // Checks if parentheses are valid

    if results[function.token_position] != "(" {
        function.status = false;
        function.error_msg = String::from("Invalid Syntax \"(\" !");
        return function;
    }

    function.next_token();

    function.gap_buffer(results);

    if results[function.token_position] != ")" {
        function.status = false;
        function.error_msg = String::from("Invalid Syntax \")\" !");
        return function;
    }

    function.next_token();

    function.gap_buffer(results);

    if results[function.token_position] != "{" {
        function.status = false;
        function.error_msg = String::from("Invalid Syntax \"{\" !");
        return function;
    }

    function.next_token();

    function.gap_buffer(results);

    function.add_child(parse_func_body(results, function.token_position, tokens));

    function
}

fn parse_statement<'a>(
    results: &'a Vec<&str>,
    token_position: usize,
    tokens: &'a Token,
) -> AstComponent {
    let mut statement = AstComponent::new(ComponentType::Statement, String::new(), token_position);

    let key_word = Regex::new(tokens.key_words).unwrap();

    if !key_word.is_match(results[statement.token_position]) {
        statement.status = false;
        statement.error_msg = format!(
            "Invalid statement, no keyword! Token position {}!",
            token_position
        );
        return statement;
    }

    statement.add_data(results);

    statement.next_token();

    if results[statement.token_position] != r" " && results[statement.token_position] != r"\n" {
        statement.status = false;
        statement.error_msg = format!(
            "Invalid statement, no gap after return keyword! Token position {}!",
            token_position
        );
        return statement;
    }

    statement.next_token();

    statement.gap_buffer(results);

    statement.add_child(parse_expression(results, statement.token_position, tokens));

    if results[statement.token_position] != ";" {
        statement.status = false;
        statement.error_msg = format!(
            "Invalid statement, no semicolon! Token position {}!",
            token_position
        );
        return statement;
    }

    statement.next_token();

    statement.gap_buffer(results);

    statement
}

fn parse_expression<'a>(
    results: &'a Vec<&str>,
    token_position: usize,
    tokens: &'a Token,
) -> AstComponent {
    let mut expression =
        AstComponent::new(ComponentType::Expression, String::new(), token_position);

    let types = Regex::new(tokens.types).unwrap();

    if !types.is_match(results[expression.token_position]) {
        expression.status = false;
        expression.error_msg = format!(
            "Invalid expression, wrong type! Token position {}",
            expression.token_position
        );
        return expression;
    }

    expression.add_data(results);

    expression.next_token();

    expression.gap_buffer(results);

    expression
}

fn parse_func_body<'a>(
    results: &'a Vec<&str>,
    token_position: usize,
    tokens: &'a Token,
) -> AstComponent {
    let mut body = AstComponent::new(ComponentType::FuncBody, String::new(), token_position);
    body.gap_buffer(results);

    let key_words = Regex::new(tokens.key_words).unwrap();

    if !key_words.is_match(results[body.token_position]) {
        body.status = false;
        body.error_msg = format!(
            "Statement not found! Token position {}",
            body.token_position
        );
        return body;
    }

    while results[body.token_position] != "}" {
        body.add_child(parse_statement(results, body.token_position, tokens));

        body.next_token();

        body.gap_buffer(results);

        if !key_words.is_match(results[body.token_position]) && results[body.token_position] != "}"
        {
            body.status = false;
            body.error_msg = format!(
                "Statement not found! Token position {}",
                body.token_position
            );
            return body;
        }
    }

    if results[body.token_position] != "}" {
        body.status = false;
        body.error_msg = String::from("Invalid body/ No closing bracket!");
        return body;
    }

    body
}

fn write_assembly<'a>(program: &AstComponent, tokens: &Token, mut file: impl Write) {
    for child in &program.children {
        match child.component_type {
            ComponentType::Expression => (),
            ComponentType::Operator => (),
            ComponentType::FuncBody => (),
            ComponentType::Variable => (),
            _ => writeln!(file, "{}", child.data).expect("Failed to write"),
        }
        write_assembly(child, tokens, &mut file)
    }
}

fn write_globl_func(function: &AstComponent) -> String {
    let assembly = String::new();
    assembly.push_str(format!(    .glob _{}\n_{});
}
