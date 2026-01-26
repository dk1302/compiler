use regex::Regex;
use std::collections::HashMap;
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

    let mut token_types = TokenTypes::new();

    let parse_tokens = Regex::new(token_types.combined().as_str()).unwrap();

    let tokens: Vec<_> = parse_tokens
        .find_iter(&contents)
        .map(|token| token.as_str())
        .collect();

    let mut program = Program::new(&tokens, &token_types);

    program.parse();

    program.structure.print_children(&program.structure);

    println!("{}", program.errors.join("\n"));
    println!("{}", program.assembly.join(""));

    // Write assembly to output file

    Ok(())
}

struct TokenTypes {
    syntax: String,
    gap: String,
    boolean: String,
    id: String,
    types: String,
    key_words: String,
    integer: String,
}

impl TokenTypes {
    fn new() -> TokenTypes {
        TokenTypes {
            syntax: String::from(r"\{|\}|\(|\)|,|"),
            types: String::from(r"int|"),
            key_words: String::from(r"return|"),
            gap: String::from(r"\n| |"),
            integer: String::from(r"[0-9]+|"),
            boolean: String::from(r"true|false|"),
            id: String::from(r"[a-zA-Z]\w*"),
        }
    }

    fn combined(&mut self) -> String {
        format!(
            r"{}{}{}{}{}{}{}",
            self.boolean, self.syntax, self.types, self.key_words, self.gap, self.integer, self.id
        )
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
    children: Vec<AstComponent>,
    component_type: ComponentType,
    value: Option<String>,
}

impl AstComponent {
    fn new(component_type: ComponentType) -> AstComponent {
        AstComponent {
            children: Vec::new(),
            component_type,
            value: None,
        }
    }

    fn add_child(&mut self, child: AstComponent) -> () {
        self.children.push(child);
    }

    fn print_children(&self, node: &AstComponent) -> () {
        println!("{} -> ", node.component_type);

        for child in &node.children {
            println!("{}", child.component_type);
            println!("\n");
            if child.value.is_some() {
                println!("Value: {}", child.value.as_ref().unwrap());
                println!("\n\n");
            }
            println!("\n");
        }

        for child in &node.children {
            self.print_children(child);
        }
    }
}

struct Program<'a> {
    tokens: &'a Vec<&'a str>,
    token_types: &'a TokenTypes,
    token_position: usize,
    assembly: Vec<String>,
    structure: AstComponent,
    errors: Vec<String>,
}

impl<'a> Program<'a> {
    fn new(tokens: &'a Vec<&str>, token_types: &'a TokenTypes) -> Program<'a> {
        Program {
            tokens,
            token_types,
            token_position: 0,
            assembly: Vec::new(),
            errors: Vec::new(),
            structure: AstComponent::new(ComponentType::Program),
        }
    }

    fn next_token(&mut self) -> () {
        self.token_position += 1;
        while self.token_position < self.tokens.len()
            && (self.tokens[self.token_position] == " " || self.tokens[self.token_position] == "\n")
        {
            self.token_position += 1;
        }
    }

    fn parse(&mut self) {
        while self.token_position < self.tokens.len() {
            match self.tokens[self.token_position] {
                "int" => {
                    let function = self.function();
                    self.structure.add_child(function);
                }
                " " | "\n" => {
                    self.token_position += 1;
                }
                _ => {
                    self.errors.push(String::from(format!(
                        "Unexpected token at position {}: {}",
                        self.token_position, self.tokens[self.token_position]
                    )));
                    self.token_position += 1;
                }
            }
        }
    }

    fn function(&mut self) -> AstComponent {
        let mut function = AstComponent::new(ComponentType::Function);

        // Check if function type is valid, continues if so

        if self.tokens[self.token_position] != "int" {
            self.errors.push(String::from("Function type is invalid!"));
            return function;
        }

        self.next_token();

        //Checks if function id is valid

        let id_pattern = Regex::new(self.token_types.id.as_str()).unwrap();

        if !id_pattern.is_match(self.tokens[self.token_position]) {
            self.errors.push(String::from("Function id is invalid!"));
            return function;
        }

        self.assembly.push(format!(
            "    .globl _{}\n_{}:\n",
            self.tokens[self.token_position], self.tokens[self.token_position]
        ));

        self.next_token();

        // Checks if parentheses are valid

        if self.tokens[self.token_position] != "(" {
            self.errors.push(String::from("Invalid Syntax \"(\" !"));
            return function;
        }

        // function.add_child(self.func_parameters());

        if self.tokens[self.token_position] != ")" {
            self.errors.push(String::from("Invalid Syntax \")\" !"));
            return function;
        }

        self.next_token();

        if self.tokens[self.token_position] != "{" {
            self.errors.push(String::from("Invalid Syntax \"{\" !"));
            return function;
        }

        function.add_child(self.func_body());

        function
    }

    fn func_parameters(&mut self) -> AstComponent {
        let mut parameters = AstComponent::new(ComponentType::Variable);
        // Currently no parameters supported
        while self.token_position < self.tokens.len() && self.tokens[self.token_position] != ")" {
            match self.tokens[self.token_position] {
                "void" => {
                    parameters.value = Some(String::from("void"));
                    self.next_token();
                }
                " " | "\n" => {
                    self.next_token();
                }
                _ => {}
            }
        }
        self.next_token();
        parameters
    }

    fn func_body(&mut self) -> AstComponent {
        let mut body = AstComponent::new(ComponentType::FuncBody);
        while self.token_position < self.tokens.len() && self.tokens[self.token_position] != "}" {
            match self.tokens[self.token_position] {
                "return" => {
                    body.add_child(self.return_statement());
                }
                " " | "\n" => {
                    self.token_position += 1;
                }
                _ => {
                    self.errors.push(String::from(format!(
                        "Unexpected token in function body at position {}: {}",
                        self.token_position, self.tokens[self.token_position]
                    )));
                    self.token_position += 1;
                }
            }
        }

        if self.tokens[self.token_position] != "}" {
            self.errors
                .push(String::from("Function body not properly closed with '}'!"));
        }

        self.next_token();

        body
    }

    fn return_statement(&mut self) -> AstComponent {
        let mut statement = AstComponent::new(ComponentType::Statement);

        // Check for 'return' keyword
        if self.tokens[self.token_position] != "return" {
            self.errors
                .push(String::from("Statement does not start with 'return'!"));
            return statement;
        }

        self.next_token();

        // Parse expression
        let expression = self.expression();

        self.assembly.push(format!(
            "    movl ${}, %eax\n    ret\n",
            expression.value.as_ref().unwrap()
        ));

        // Check for semicolon
        if self.tokens[self.token_position] != ";" {
            self.errors
                .push(String::from("Statement does not end with ';'!"));
            return statement;
        }

        self.next_token();

        statement.add_child(expression);

        statement
    }

    fn expression(&mut self) -> AstComponent {
        let mut expression = AstComponent::new(ComponentType::Expression);

        // Check for integer value
        let integer_pattern = Regex::new(self.token_types.integer.as_str()).unwrap();
        if !integer_pattern.is_match(self.tokens[self.token_position]) {
            self.errors
                .push(String::from("Expression does not contain a valid integer!"));
            return expression;
        }

        expression.value = Some(self.tokens[self.token_position].to_string());

        self.next_token();

        expression
    }
}
