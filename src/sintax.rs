use crate::lexer::{Lexer, Number, Token};
use crate::table::SymbolKind;
use crate::tree_display::print_expression;
use crate::visitor::{Visitable, Visitor};
use crate::{Symbol, SymbolTable, UseType};
use core::{num, panic};
use std::process::exit;

#[derive(Debug, PartialEq, Clone)]
pub enum DataType {
    Integer,
    Float,
    String,
    Boolean,
    // Void is used for functions that do not return a value,
    // variables that have no type, and expressions with faulty typing
    Void,
    // Undefined is used for identifiers that have not been initialized
    Undefined,
    Array(Box<DataType>, i32),
    Tuple(Vec<DataType>),
    Identifier(String),
}

#[derive(Debug)]
pub enum Literal {
    Number(Number),
    String(String),
    Boolean(bool),
}

impl Visitable for Literal {
    fn accept(&self, visitor: &mut dyn Visitor) -> String {
        match self {
            Literal::Number(number) => visitor.visit_number(number),
            Literal::String(string) => visitor.visit_string(string),
            Literal::Boolean(boolean) => visitor.visit_boolean(boolean),
        }
    }
}

#[derive(Debug)]
pub enum Expresion {
    Literal(Literal),
    Identifier(String),
    Binary(Box<Expresion>, Token, Box<Expresion>),
    FnCall(String, Vec<Expresion>),
    Tuple(Vec<Expresion>),
    Array(Vec<Expresion>),
    Index(Box<Expresion>, Box<Expresion>),
    Member(Box<Expresion>, String),
    TupleIndex(Box<Expresion>, usize),
    Unary(Token, Box<Expresion>),
    Range(Box<Expresion>, Box<Expresion>, bool), // bool indica si es inclusivo
    Repeat(Box<Expresion>, Box<Expresion>),
}

impl Expresion {
    // a function take a token and return the literal value of the token, if the token is not a literal return None
    fn get_literal(token: Token) -> Option<Literal> {
        match token {
            Token::Number(value) => match value {
                Number::Integer(value) => Some(Literal::Number(Number::Integer(value))),
                Number::Float(value) => Some(Literal::Number(Number::Float(value))),
            },
            Token::String(value) => Some(Literal::String(value)),
            Token::True => Some(Literal::Boolean(true)),
            Token::False => Some(Literal::Boolean(false)),
            _ => None,
        }
    }
}

impl Visitable for Expresion {
    fn accept(&self, visitor: &mut dyn Visitor) -> String {
        match self {
            Expresion::Literal(literal) => visitor.visit_literal(literal),
            Expresion::Identifier(identifier) => visitor.visit_identifier(identifier),
            Expresion::Binary(left, operator, right) => visitor.visit_binary(left, operator, right),
            Expresion::FnCall(name, args) => visitor.visit_fn_call(name, args),
            Expresion::Array(elements) => visitor.visit_array(elements),
            Expresion::Unary(operator, operand) => visitor.visit_unary(operator, operand),
            Expresion::Range(start, end, inclusive) => visitor.visit_range(start, end, *inclusive),
            Expresion::Tuple(elements) => visitor.visit_tuple(elements),
            Expresion::Index(array, index) => visitor.visit_index(array, index),
            Expresion::Member(object, member) => visitor.visit_member(object, member),
            Expresion::TupleIndex(tuple, index) => visitor.visit_tuple_index(tuple, *index),
            Expresion::Repeat(value, count) => visitor.visit_repeat(value, count),
        }
    }
}

#[derive(Debug)]
pub enum Statement {
    Expr(Expresion),
    Declaration(String, Option<Expresion>),
    Assignment(Expresion, Expresion),
    If(Expresion, Vec<Statement>, Option<Box<Statement>>, u32),
    Loop(Vec<Statement>, u32),
    For(String, Expresion, Vec<Statement>, u32),
    FnDeclaration(String, Vec<String>, Vec<Statement>, u32),
    Return(Option<Expresion>),
    While(Expresion, Vec<Statement>, u32),
}

impl Visitable for Statement {
    fn accept(&self, visitor: &mut dyn Visitor) -> String {
        match self {
            Statement::Expr(expression) => visitor.visit_expression_statement(expression),
            Statement::Declaration(id, expression) => visitor.visit_declaration(id, expression),
            Statement::Assignment(left, right) => visitor.visit_assignment(left, right),
            Statement::If(condition, block, else_block, scope_id) => {
                visitor.visit_if(condition, block, else_block, *scope_id)
            }
            Statement::Loop(block, scope_id) => visitor.visit_loop(block, *scope_id),
            Statement::For(id, exp, block, scope_id) => {
                visitor.visit_for(id, exp, block, *scope_id)
            }
            Statement::FnDeclaration(id, params, block, scope_id) => {
                visitor.visit_fn_declaration(id, params, block, *scope_id)
            }
            Statement::Return(exp) => visitor.visit_return(exp),
            Statement::While(condition, block, scope_id) => {
                visitor.visit_while(condition, block, *scope_id)
            }
        }
    }
}

pub struct Sintax<'a> {
    lexer: Lexer<'a>,
    pub program: Vec<Statement>,
    pub table: SymbolTable,
    current_scope_id: u32,
}

impl<'a> Sintax<'a> {
    pub fn new(lexer: Lexer) -> Sintax {
        Sintax {
            lexer,
            program: Vec::new(),
            table: SymbolTable::new(),
            current_scope_id: 0,
        }
    }

    pub fn parse(&mut self) {
        let mut program = Vec::new();
        while self.lexer.peek_token() != Token::Eof {
            program.push(self.parse_statement());
        }
        self.program = program;
        // println!("{:?}", self.program);
    }

    fn parse_statement(&mut self) -> Statement {
        let token = self.lexer.peek_token();
        match token {
            Token::Let | Token::Const => self.parse_declaration(),
            Token::If => self.parse_if(),
            Token::Loop => self.parse_loop(),
            Token::For => self.parse_for_loop(),
            Token::Function => self.func_declaration(),
            Token::Return => self.parse_return(),
            Token::While => self.parse_while(),

            // TODO! recivisar mas tarde,erga se me olvido que queria reviasar :(
            Token::Identifier(_) => {
                // this is a hack to check all the next tokens without consuming them
                let current = self.lexer.save_position();
                self.lexer.get_next_token(); // consume identifier
                match self.lexer.peek_token() {
                    Token::Equal => {
                        self.lexer.restore_position(current);
                        self.parse_assignment()
                    }
                    Token::Dot | Token::LeftBracket => {
                        self.lexer.restore_position(current);
                        let expr = self.parse_expresion();
                        if self.lexer.peek_token() == Token::Equal {
                            self.lexer.get_next_token(); // consume '='
                            let value = self.parse_expresion();
                            if self.lexer.get_next_token() == Token::Semicolon {
                                Statement::Assignment(expr, value)
                            } else {
                                let (line, col) = self.lexer.get_current_position();
                                eprintln!("Expected semicolon at line {} col {}", line, col);
                                exit(1);
                            }
                        } else {
                            let (line, col) = self.lexer.get_current_position();
                            eprintln!("Expected '=' at line {} col {}", line, col);
                            exit(1);
                        }
                    }
                    _ => {
                        self.lexer.restore_position(current);
                        self.parse_expresion_statement()
                    }
                }
            }
            _ => {
                let exp = self.parse_expresion();
                if self.lexer.get_next_token() == Token::Semicolon {
                    Statement::Expr(exp)
                } else {
                    eprintln!("Expected semicolon");
                    exit(1);
                }
            }
        }
    }

    fn parse_tuple(&mut self) -> Expresion {
        let mut elements = Vec::new();
        while self.lexer.peek_token() != Token::RightParen {
            elements.push(self.parse_expresion());
            match self.lexer.peek_token() {
                Token::Comma => {
                    self.lexer.get_next_token();
                }
                Token::RightParen => {
                    break;
                }
                _ => {
                    let (line, col) = self.lexer.get_current_position();
                    eprintln!("Expected ',' or ')' at line {} col {}", line, col);
                    exit(1);
                }
            }
        }
        if self.lexer.get_next_token() == Token::RightParen {
            Expresion::Tuple(elements)
        } else {
            let (line, col) = self.lexer.get_current_position();
            eprintln!("Expected ')' at line {} col {}", line, col);
            exit(1);
        }
    }

    // TODO! agregar lo de [element; size]
    fn parse_array(&mut self) -> Expresion {
        let mut elements = Vec::new();
        let mut is_repeat = false;

        let x = self.lexer.peek_token();
        while self.lexer.peek_token() != Token::RightBracket {
            elements.push(self.parse_expresion());
            match self.lexer.peek_token() {
                Token::Comma => {
                    self.lexer.get_next_token();
                }

                Token::Semicolon => {
                    self.lexer.get_next_token();
                    is_repeat = true;
                    break;
                }

                Token::RightBracket => {
                    break;
                }
                _ => {
                    let (line, col) = self.lexer.get_current_position();
                    eprintln!("Expected ',' or ']' at line {} col {}", line, col);
                    exit(1);
                }
            }
        }

        if is_repeat {
            let count = self.parse_expresion();
            if self.lexer.get_next_token() == Token::RightBracket {
                let exp = elements.pop().unwrap();

                return Expresion::Repeat(Box::new(exp), Box::new(count));
            } else {
                let (line, col) = self.lexer.get_current_position();
                eprintln!("Expected ']' at line {} col {}", line, col);
                exit(1);
            }
        }

        if self.lexer.get_next_token() == Token::RightBracket {
            Expresion::Array(elements)
        } else {
            let (line, col) = self.lexer.get_current_position();
            eprintln!("Expected ']' at line {} col {}", line, col);
            exit(1);
        }
    }

    fn parse_return(&mut self) -> Statement {
        self.lexer.get_next_token(); // consume return
        let exp = if self.lexer.peek_token() == Token::Semicolon {
            None
        } else {
            Some(self.parse_expresion())
        };
        if self.lexer.get_next_token() == Token::Semicolon {
            Statement::Return(exp)
        } else {
            let (line, col) = self.lexer.get_current_position();
            eprintln!("Expected semicolon at line {} col {}", line, col);
            exit(1);
        }
    }

    fn func_declaration(&mut self) -> Statement {
        self.lexer.get_next_token(); // consume fn

        // check if the next token is an identifier
        let id = match self.lexer.get_next_token() {
            Token::Identifier(id) => id,
            _ => {
                let (line, col) = self.lexer.get_current_position();
                eprintln!("Expected identifier at line {} col {}", line, col);
                exit(1);
            }
        };

        // check if the next token is a left paren
        if self.lexer.get_next_token() == Token::LeftParen {
            let mut params = Vec::new();
            let mut param_types = Vec::new();
            if self.lexer.peek_token() != Token::RightParen {
                loop {
                    match self.lexer.get_next_token() {
                        Token::Identifier(id) => {
                            let data_type = self.parse_type();
                            if data_type.is_none() {
                                let (line, col) = self.lexer.get_current_position();
                                eprintln!("Expected data type at line {} col {}", line, col);
                                exit(1);
                            }
                            param_types.push(data_type.clone().unwrap());
                            params.push(id.clone());
                        }
                        _ => {
                            let (line, col) = self.lexer.get_current_position();
                            eprintln!("Expected identifier at line {} col {}", line, col);
                            exit(1);
                        }
                    }
                    match self.lexer.peek_token() {
                        Token::Comma => {
                            self.lexer.get_next_token();
                        }
                        Token::RightParen => {
                            self.lexer.get_next_token();
                            break;
                        }
                        _ => {
                            let (line, col) = self.lexer.get_current_position();
                            eprintln!("Expected ',' or ')' at line {} col {}", line, col);
                            exit(1);
                        }
                    }
                }
            } else {
                self.lexer.get_next_token();
            }

            // check the return type of the function
            let return_type = self.parse_return_type();
            if return_type.is_none() {
                let (line, col) = self.lexer.get_current_position();
                eprintln!("Expected '-> type' at line {} col {}", line, col);
                exit(1);
            }

            let (line, _) = self.lexer.get_current_position();
            self.table.insert(Symbol::function(
                id.clone(),
                line,
                0,
                UseType::Declaration,
                return_type,
                params.clone(),
                param_types.clone(),
            ));

            let scope_id = self.generate_scope_id();
            self.table.create_scope(scope_id);
            self.table.enter_scope(scope_id);
            let block = self.parse_block();
            self.table.exit_scope();
            Statement::FnDeclaration(id, params, block, scope_id)
        } else {
            let (line, col) = self.lexer.get_current_position();
            eprintln!("Expected '(' at line {} col {}", line, col);
            exit(1);
        }
    }

    fn parse_while(&mut self) -> Statement {
        self.lexer.get_next_token(); // consume while
                                     // the parenthesis is optional
        let mut have_left_paren: bool = false;

        if self.lexer.peek_token() == Token::LeftParen {
            self.lexer.get_next_token(); // consume (
            have_left_paren = true;
        }

        let condition = self.parse_expresion();

        if have_left_paren && self.lexer.peek_token() == Token::RightParen {
            self.lexer.get_next_token(); // consume )

            let scope_id = self.generate_scope_id();
            self.table.create_scope(scope_id);
            self.table.enter_scope(scope_id);
            let block = self.parse_block();
            self.table.exit_scope();
            return Statement::While(condition, block, scope_id);
        }

        if !have_left_paren && self.lexer.peek_token() != Token::RightParen {
            let scope_id = self.generate_scope_id();
            self.table.create_scope(scope_id);
            self.table.enter_scope(scope_id);
            let block = self.parse_block();
            self.table.exit_scope();
            return Statement::While(condition, block, scope_id);
        }

        let (line, col) = self.lexer.get_current_position();
        eprintln!("Expected ')' at line {} col {}", line, col);
        exit(1);
    }

    fn parse_for_loop(&mut self) -> Statement {
        self.lexer.get_next_token(); // for

        if self.lexer.get_next_token() != Token::LeftParen {
            let (line, col) = self.lexer.get_current_position();
            eprintln!("Expected '(' at line {} col {}", line, col);
            exit(1);
        }

        if let Token::Identifier(id) = self.lexer.get_next_token() {
            if self.lexer.get_next_token() == Token::In {
                let exp = self.parse_expresion();

                if self.lexer.get_next_token() != Token::RightParen {
                    let (line, col) = self.lexer.get_current_position();
                    eprintln!("Expected ')' at line {} col {}", line, col);
                    exit(1);
                }

                let scope_id = self.generate_scope_id();
                self.table.create_scope(scope_id);
                self.table.enter_scope(scope_id);
                let block = self.parse_block();
                self.table.exit_scope();
                Statement::For(id, exp, block, scope_id)
            } else {
                let (line, col) = self.lexer.get_current_position();
                eprintln!("Expected 'in' at line {} col {}", line, col);
                exit(1);
            }
        } else {
            let (line, col) = self.lexer.get_current_position();
            eprintln!("Expected identifier at line {} col {}", line, col);
            exit(1);
        }
    }

    fn parse_loop(&mut self) -> Statement {
        self.lexer.get_next_token(); // consume loop
        let scope_id = self.generate_scope_id();
        self.table.create_scope(scope_id);
        self.table.enter_scope(scope_id);
        let block = self.parse_block();
        self.table.exit_scope();
        Statement::Loop(block, scope_id)
    }

    fn parse_if(&mut self) -> Statement {
        self.lexer.get_next_token(); // consume if
        if self.lexer.get_next_token() == Token::LeftParen {
            // consume (
            let condition = self.parse_expresion(); // consume inner expresion
            if self.lexer.get_next_token() == Token::RightParen {
                // consume )
                let scope_id = self.generate_scope_id();
                self.table.create_scope(scope_id);
                self.table.enter_scope(scope_id);
                let block = self.parse_block();
                self.table.exit_scope();
                let else_block = if self.lexer.peek_token() == Token::Else {
                    self.lexer.get_next_token();
                    if self.lexer.peek_token() == Token::If {
                        Some(Box::new(self.parse_if()))
                    } else {
                        self.table.enter_scope(scope_id);
                        let else_block = Some(Box::new(Statement::If(
                            Expresion::Literal(Literal::Boolean(true)),
                            self.parse_block(),
                            None,
                            scope_id,
                        )));
                        self.table.exit_scope();
                        else_block
                    }
                } else {
                    None
                };
                Statement::If(condition, block, else_block, scope_id)
            } else {
                let (line, col) = self.lexer.get_current_position();
                eprintln!("Expected ')' at line {} col {}", line, col);
                exit(1);
            }
        } else {
            let (line, col) = self.lexer.get_current_position();
            eprintln!("Expected '(' at line {} col {}", line, col);
            exit(1);
        }
    }

    fn parse_block(&mut self) -> Vec<Statement> {
        let mut block = Vec::new();
        self.lexer.get_next_token(); // consume  {
        while self.lexer.peek_token() != Token::RightBrace && self.lexer.peek_token() != Token::Eof
        {
            block.push(self.parse_statement());
        }

        if self.lexer.get_next_token() != Token::RightBrace {
            let (line, col) = self.lexer.get_current_position();
            eprintln!("Expected '}}' at line {} col {}", line, col);
            exit(1);
        }
        block
    }

    fn parse_assignment(&mut self) -> Statement {
        let token = self.lexer.get_next_token();
        let id = match token {
            Token::Identifier(id) => id,
            _ => {
                println!("wtf bro {}", token);
                let (line, col) = self.lexer.get_current_position();
                eprintln!("Expected identifier at line {} col {}", line, col);
                exit(1);
            }
        };
        if self.lexer.get_next_token() == Token::Equal {
            let exp = self.parse_expresion();
            if self.lexer.get_next_token() == Token::Semicolon {
                Statement::Assignment(Expresion::Identifier(id), exp)
            } else {
                let (line, col) = self.lexer.get_current_position();
                eprintln!("Expected semicolon at line {} col {}", line, col);
                exit(1);
            }
        } else {
            let (line, col) = self.lexer.get_current_position();
            eprintln!("Expected '=' at line {} col {}", line, col);
            exit(1);
        }
    }

    fn parse_declaration(&mut self) -> Statement {
        let is_const: bool = self.lexer.get_next_token() == Token::Const;
        let id = self.lexer.get_next_token();

        match id {
            Token::Identifier(id) => {
                let data_type = self.parse_type();
                let expresion = if self.lexer.peek_token() == Token::Equal {
                    self.lexer.get_next_token(); // consume '='
                    Some(self.parse_expresion())
                } else {
                    None
                };

                if is_const && (expresion.is_none() || data_type.is_none()) {
                    let (line, col) = self.lexer.get_current_position();
                    eprintln!(
                        "Syntax Error [Line {}, Column {}]: Const declarations must include both a type annotation and an initial value.",
                        line, col
                    );
                    exit(1);
                }

                let (line, col) = self.lexer.get_current_position();
                if self.lexer.get_next_token() == Token::Semicolon {
                    self.table.insert(Symbol::variable(
                        id.clone(),
                        line,
                        0,
                        UseType::Declaration,
                        data_type,
                    ));
                    Statement::Declaration(id, expresion)
                } else {
                    eprintln!("Expected semicolon at line {} col {}", line, col);
                    exit(1);
                }
            }
            _ => {
                let (line, col) = self.lexer.get_current_position();
                let const_str = if is_const { "const" } else { "let" };
                eprintln!(
                    "Syntax error at line {} column {}: expected an identifier after '{}' but found '{}'.",
                    line, col, const_str, id
                );
                exit(1);
            }
        }
    }

    // EBNF Grammar  using the extended Backus-Naur Form
    // the grammar have to define the operator precedence
    // <expresion> ::=  <literal> | <expresion> <operator> <expresion> | <id> {  <acess_or_call>  }
    // <acess_or_call> ::= "." <id> |  "(" <listarg> ")"
    // <literal> ::= <number> | <fncall>
    // <fncall> ::=   <identifier> "("  <arg>?  <listarg> ')'
    // <listarg>  ::=  [ <arg> { , <arg>} ]
    // <number> ::= <integer> | <float>
    // <integer> ::= <digit>+
    // <float> ::= <digit>+ "." <digit>+
    // <operator> ::= "+" | "-" | "*" | "/" | "%" | "**"

    fn parse_expresion_statement(&mut self) -> Statement {
        let exp = self.parse_expresion();
        if self.lexer.get_next_token() == Token::Semicolon {
            Statement::Expr(exp)
        } else {
            let (line, col) = self.lexer.get_current_position();
            eprintln!("Expected semicolon at line {} col {}", line, col);
            exit(1);
        }
    }

    fn parse_expresion(&mut self) -> Expresion {
        self.parse_logical_or()
    }

    fn parse_logical_or(&mut self) -> Expresion {
        let mut left = self.parse_logical_and();
        while self.lexer.peek_token() == Token::LogicalOperator("||".to_string()) {
            let operator = self.lexer.get_next_token();
            let right = self.parse_logical_and();
            left = Expresion::Binary(Box::new(left), operator, Box::new(right));
        }
        left
    }

    fn parse_logical_and(&mut self) -> Expresion {
        let mut left = self.parse_comparison();
        while self.lexer.peek_token() == Token::LogicalOperator("&&".to_string()) {
            let operator = self.lexer.get_next_token();
            let right = self.parse_comparison();
            left = Expresion::Binary(Box::new(left), operator, Box::new(right));
        }
        left
    }

    fn parse_comparison(&mut self) -> Expresion {
        let mut left = self.parse_term();
        while self.lexer.peek_token() == Token::LogicalOperator("<".to_string())
            || self.lexer.peek_token() == Token::LogicalOperator(">".to_string())
            || self.lexer.peek_token() == Token::LogicalOperator("<=".to_string())
            || self.lexer.peek_token() == Token::LogicalOperator(">=".to_string())
            || self.lexer.peek_token() == Token::LogicalOperator("==".to_string())
            || self.lexer.peek_token() == Token::LogicalOperator("!=".to_string())
        {
            let operator = self.lexer.get_next_token();
            let right = self.parse_term();
            left = Expresion::Binary(Box::new(left), operator, Box::new(right));
        }
        left
    }

    fn parse_term(&mut self) -> Expresion {
        let mut left = self.parse_factor();
        while self.lexer.peek_token() == Token::Operator("+".to_string())
            || self.lexer.peek_token() == Token::Operator("-".to_string())
        {
            let operator = self.lexer.get_next_token();
            let right = self.parse_factor();
            left = Expresion::Binary(Box::new(left), operator, Box::new(right));
        }
        left
    }

    fn parse_factor(&mut self) -> Expresion {
        let mut left = self.parse_expoperator();
        while self.lexer.peek_token() == Token::Operator("*".to_string())
            || self.lexer.peek_token() == Token::Operator("/".to_string())
            || self.lexer.peek_token() == Token::Operator("%".to_string())
        {
            let operator = self.lexer.get_next_token();
            let right = self.parse_expoperator();
            left = Expresion::Binary(Box::new(left), operator, Box::new(right));
        }

        left
    }

    // this is for exponentiation and precedence
    fn parse_expoperator(&mut self) -> Expresion {
        let mut left = self.parse_unary();
        while self.lexer.peek_token() == Token::Operator("**".to_string()) {
            let operator = self.lexer.get_next_token();
            let right = self.parse_unary();
            left = Expresion::Binary(Box::new(left), operator, Box::new(right));
        }
        left
    }

    fn parse_unary(&mut self) -> Expresion {
        if self.lexer.peek_token() == Token::Operator("-".to_string())
            || self.lexer.peek_token() == Token::Operator("!".to_string())
        {
            let operator = self.lexer.get_next_token();
            let right = self.parse_unary(); // Recursively parse unary to handle multiple unary operators
            return Expresion::Unary(operator, Box::new(right));
        }
        self.parse_literal()
    }

    fn parse_literal(&mut self) -> Expresion {
        let token = self.lexer.get_next_token();

        match token {
            Token::Number(start) => {
                if self.lexer.peek_token() == Token::Range
                    || self.lexer.peek_token() == Token::RangeInclusive
                {
                    let inclusive = self.lexer.get_next_token() == Token::RangeInclusive;
                    let end = self.parse_expresion();
                    return Expresion::Range(
                        Box::new(Expresion::Literal(Literal::Number(start))),
                        Box::new(end),
                        inclusive,
                    );
                }

                return Expresion::Literal(Literal::Number(start));
            }
            _ => {
                if let Some(literal) = Expresion::get_literal(token.clone()) {
                    return Expresion::Literal(literal);
                }
            }
        }

        match token {
            Token::Identifier(id) => match self.lexer.peek_token() {
                Token::LeftParen => self.parse_fncall(id),
                Token::Dot | Token::LeftBracket => {
                    let mut expr = Expresion::Identifier(id);
                    expr = self.parse_index_arr_tupla(expr);
                    expr
                }
                _ => Expresion::Identifier(id.to_owned()),
            },
            Token::LeftBracket => self.parse_array(),
            Token::LeftParen => {
                let state = self.lexer.save_position();
                let mut is_tuple = false;

                while self.lexer.peek_token() != Token::RightParen {
                    if self.lexer.peek_token() == Token::Comma {
                        is_tuple = true;
                        break;
                    }
                    self.lexer.get_next_token();
                }

                self.lexer.restore_position(state);

                if is_tuple {
                    self.parse_tuple()
                } else {
                    let exp = self.parse_expresion();
                    if self.lexer.get_next_token() == Token::RightParen {
                        exp
                    } else {
                        let (line, col) = self.lexer.get_current_position();
                        eprintln!("Expected ')' at line {} col {}", line, col);
                        exit(1);
                    }
                }
            }
            _ => {
                let (line, col) = self.lexer.get_current_position();
                eprintln!(
                    "Expected an expression but found '{}' at line {} column {}",
                    token, line, col
                );
                exit(1);
            }
        }
    }

    fn parse_fncall(&mut self, name: String) -> Expresion {
        self.lexer.get_next_token(); // consume (
        let mut args: Vec<Expresion> = Vec::new();

        if self.lexer.peek_token() == Token::RightParen {
            self.lexer.get_next_token(); // consume )
        } else {
            loop {
                args.push(self.parse_expresion());

                match self.lexer.peek_token() {
                    Token::Comma => {
                        self.lexer.get_next_token();
                    }
                    Token::RightParen => {
                        self.lexer.get_next_token();
                        break;
                    }
                    _ => {
                        eprintln!("bad call function");
                        exit(1);
                    }
                }
            }
        }

        Expresion::FnCall(name, args)
    }

    // (u32,u32) _ [u32,usize]

    // TODO! add type for  tuple
    fn parse_type(&mut self) -> Option<DataType> {
        if self.lexer.peek_token() == Token::Colon {
            self.lexer.get_next_token(); // consume ':'
            Some(self.get_unit_type())
        } else {
            None
        }
    }

    fn parse_return_type(&mut self) -> Option<DataType> {
        if self.lexer.peek_token() == Token::ArrowType {
            self.lexer.get_next_token(); // consume '->'
            match self.lexer.get_next_token() {
                Token::TypeInt => Some(DataType::Integer),
                Token::TypeFloat => Some(DataType::Float),
                Token::TypeString => Some(DataType::String),
                Token::TypeBool => Some(DataType::Boolean),
                _ => {
                    let (line, col) = self.lexer.get_current_position();
                    eprintln!("Expected data type at line {} col {}", line, col);
                    exit(1);
                }
            }
        } else {
            None
        }
    }

    fn get_unit_type(&mut self) -> DataType {
        match self.lexer.get_next_token() {
            Token::TypeInt => DataType::Integer,
            Token::TypeFloat => DataType::Float,
            Token::TypeString => DataType::String,
            Token::TypeBool => DataType::Boolean,
            Token::LeftBracket => {
                let data_type = self.get_unit_type();
                if self.lexer.get_next_token() == Token::Semicolon {
                    let size = self.lexer.get_next_token();
                    if let Token::Number(Number::Integer(n)) = size {
                        if self.lexer.get_next_token() == Token::RightBracket {
                            DataType::Array(Box::new(data_type), n)
                        } else {
                            let (line, col) = self.lexer.get_current_position();
                            eprintln!("Expected '[' at line {} col {}", line, col);
                            exit(1);
                        }
                    } else {
                        let (line, col) = self.lexer.get_current_position();
                        eprintln!("Expected data type at line {} col {}", line, col);
                        exit(1);
                    }
                } else {
                    let (line, col) = self.lexer.get_current_position();
                    eprintln!("Expected ';' at line {} col {}", line, col);
                    exit(1);
                }
            }
            Token::LeftParen => {
                let mut types: Vec<DataType> = vec![];

                let mut data_type: DataType;
                while self.lexer.peek_token() != Token::RightParen {
                    data_type = self.get_unit_type();
                    types.push(data_type);

                    if self.lexer.peek_token() == Token::Comma {
                        self.lexer.get_next_token();
                    }
                }

                if self.lexer.get_next_token() != Token::RightParen {
                    let (line, col) = self.lexer.get_current_position();
                    eprintln!("Expected ) at line {} col {}", line, col);
                    exit(1);
                }

                DataType::Tuple(types)
            }
            _ => {
                let (line, col) = self.lexer.get_current_position();
                eprintln!("Expected data type at line {} col {}", line, col);
                exit(1);
            }
        }
    }

    fn generate_scope_id(&mut self) -> u32 {
        self.current_scope_id += 1;
        self.current_scope_id
    }

    // this have to allow to parse a[0].1 or a.1[0]
    fn parse_index_arr_tupla(&mut self, mut expr: Expresion) -> Expresion {
        loop {
            match self.lexer.peek_token() {
                Token::Dot => {
                    self.lexer.get_next_token(); // consume '.'
                    match self.lexer.get_next_token() {
                        Token::Number(Number::Integer(index)) => {
                            expr = Expresion::TupleIndex(Box::new(expr), index as usize);
                        }
                        Token::Identifier(member) => {
                            expr = Expresion::Member(Box::new(expr), member);
                        }
                        // the number can be float you have to split an create two tupla index
                        Token::Number(Number::Float(indexes)) => {
                            let numbers = indexes.to_string();
                            let parts: Vec<&str> = numbers.split('.').collect();
                            if parts.len() < 2 {
                                let (line, col) = self.lexer.get_current_position();
                                eprintln!("Sintax Error in Line {} and Col {}", line, col);
                                exit(1);
                            }
                            let index1: usize = parts[0].parse().unwrap();
                            let index2: usize = parts[1].parse().unwrap();
                            expr = Expresion::TupleIndex(
                                Box::new(Expresion::TupleIndex(Box::new(expr), index1)),
                                index2,
                            );
                        }
                        _ => {
                            let (line, col) = self.lexer.get_current_position();
                            eprintln!(
                                "Expected tuple index or member at line {} col {}",
                                line, col
                            );
                            exit(1);
                        }
                    }
                }
                Token::LeftBracket => {
                    self.lexer.get_next_token(); // consume '['
                    let index = self.parse_expresion();
                    if self.lexer.get_next_token() == Token::RightBracket {
                        expr = Expresion::Index(Box::new(expr), Box::new(index));
                    } else {
                        let (line, col) = self.lexer.get_current_position();
                        eprintln!("Expected ']' at line {} col {}", line, col);
                        exit(1);
                    }
                }
                _ => break,
            }
        }
        expr
    }

    pub fn semantic_check(&mut self) {
        let mut error = false;
        // Iterate over all statements in the program
        for statement in &self.program {
            // Check until a type error is found
            if !self.check_type(statement) {
                error = true;
                break;
            }
        }
        // If no type errors were found, print success message
        // TODO: This prints success even if there's a failure in the type checking, probably a recursion thing
        if !error {
            println!("Success: Type checking passed");
        }
    }

    fn check_type(&self, statement: &Statement) -> bool {
        // Checking the types involves either checking innermost statements
        // or collecting the types of the contained expressions, to then
        // check wether they match or not
        let mut type_collection: Vec<DataType> = Vec::new();
        let mut valid = false;

        match statement {
            Statement::While(cond, body, _) => {
                // Validate statements if the condition results in a boolean
                type_collection = self.collect_types(cond, type_collection);
                if type_collection[0] == DataType::Boolean {
                    for statement in body {
                        // Check until a type error is found
                        valid = self.check_type(statement);
                    }
                } else {
                    println!("Type Error: Condition in while statement must result in a boolean");
                    print_expression(cond);
                }
                valid
            }

            // Check the type of the innermost statements
            Statement::FnDeclaration(name, params, body, _) => {
                for statement in body {
                    // Check until a type error is found
                    valid = self.check_type(statement);
                    if !valid {
                        break;
                    }
                }
                valid
            }
            Statement::If(cond, body, else_stmt, _) => {
                let mut valid = false;

                // Validate statements if the condition results in a boolean
                for statement in body {
                    // Check until a type error is found
                    valid = self.check_type(statement);
                }
                if let Some(else_stmt) = else_stmt {
                    valid = self.check_type(else_stmt);
                }
                valid
            }
            Statement::Loop(body, _) => {
                for statement in body {
                    // Check until a type error is found
                    valid = self.check_type(statement);
                    if !valid {
                        break;
                    }
                }
                valid
            }
            Statement::For(var, range, body, _) => {
                let mut valid_range = false;
                // The range is given by either a range expression or an array, both of which
                // can be validated by just collecting their types, and checking if they only include
                // integers.
                let types = self.collect_types(range, type_collection);

                match range {
                    Expresion::Range(_, _, _) => {
                        if self.check_collection(types) {
                            valid_range = true;
                        }
                    }
                    Expresion::Array(_) => {
                        if types[0] == DataType::Integer {
                            valid_range = true;
                        }
                    }
                    _ => {}
                }

                // Evaluate statements only if range was valid
                if valid_range {
                    for statement in body {
                        // Check until a type error is found
                        valid = self.check_type(statement);
                        if !valid {
                            break;
                        }
                    }
                } else {
                    println!("Type Error: Invalid range, use only integers");
                    println!("{:?}", print_expression(range));
                }

                valid
            }

            // Collect the types of the contained expressions
            Statement::Return(expr) => {
                if let Some(expr) = expr {
                    type_collection = self.collect_types(expr, type_collection);
                    if !self.check_collection(type_collection.clone()) {
                        println!("Type Error: Mismatching types in statement");
                        print_expression(expr);
                        println!();
                        return false;
                    }
                    true
                } else {
                    true
                }
            }
            Statement::Declaration(id, expr) => {
                type_collection.push(self.collect_id_type(id));
                if let Some(expr) = expr {
                    type_collection = self.collect_types(expr, type_collection);
                    if !self.check_collection(type_collection.clone()) {
                        println!("Type Error: Mismatching types in declaration");
                        print!("let {} = ", id);
                        print_expression(expr);
                        println!();
                        println!("{:?}", type_collection);
                        return false;
                    }
                    true
                } else {
                    true
                }
            }
            Statement::Assignment(expr1, expr2) => {
                type_collection = self.collect_types(expr1, type_collection);
                type_collection = self.collect_types(expr2, type_collection);
                if !self.check_collection(type_collection.clone()) {
                    println!("Type Error: Mismatching types in assignment");
                    print_expression(expr1);
                    print!("= ");
                    print_expression(expr2);
                    println!();
                    println!("{:?}", type_collection);
                    return false;
                }
                true
            }
            Statement::Expr(expr) => {
                type_collection = self.collect_types(expr, type_collection);
                if !self.check_collection(type_collection.clone()) {
                    println!("Type Error: Mismatching types in expression statement");
                    print_expression(expr);
                    println!();
                    println!("{:?}", type_collection);
                }
                true
            }
        }
    }

    fn collect_types(&self, expr: &Expresion, type_collection: Vec<DataType>) -> Vec<DataType> {
        let mut type_collection = type_collection;

        match expr {
            Expresion::Repeat(expr, times) => {
                type_collection = self.collect_types(expr, type_collection);
                type_collection.push(DataType::Void);
            }

            // Collect the type of the innermost expressions
            Expresion::Binary(left, token, right) => {
                let mut left_collection: Vec<DataType> = Vec::new();
                let left_type: DataType;
                let mut right_collection: Vec<DataType> = Vec::new();
                let right_type: DataType;
                let mut bin_type: Vec<DataType> = Vec::new();

                // The idea is to recursively collect the types of the expressions, so that each pair
                // of expressions are added to the collection as a single type if they're valid.

                // WARNING: This recycles a lot of code, but it's necessary as the logic for each type of
                // binary expression is different. This could be refactored into a separate function, but
                // it would be harder to read and maintain.
                match token {
                    Token::Operator(_) => {
                        left_collection = self.collect_types(left, left_collection);
                        // Continue only if the left expression checks out and only has numbers
                        if (left_collection[0] == DataType::Integer
                            || left_collection[0] == DataType::Float)
                            && self.check_collection(left_collection.clone())
                        {
                            left_type = left_collection[0].clone();
                        } else {
                            println!("Type Error: Non-numeric types in arithmetic operation");
                            bin_type.push(DataType::Void);
                            return bin_type;
                        }

                        right_collection = self.collect_types(right, right_collection);
                        // Continue only if the right expression checks out and only has numbers
                        if (right_collection[0] == DataType::Integer
                            || right_collection[0] == DataType::Float)
                            && self.check_collection(right_collection.clone())
                        {
                            right_type = right_collection[0].clone();
                        } else {
                            println!("Type Error: Non-numeric types in arithmetic operation");
                            bin_type.push(DataType::Void);
                            return bin_type;
                        }

                        if left_type == right_type {
                            bin_type.push(left_type);
                        } else {
                            bin_type.push(DataType::Void);
                        }
                    }
                    Token::LogicalOperator(op) => {
                        // Collection for ops like && is different to ==, !=, etc.
                        match op.as_str() {
                            "||" | "&&" => {
                                // Same logic as arithmetic operations, but allows and returns boolean expressions exclusively
                                left_collection = self.collect_types(left, left_collection);
                                // Continue only if the left expression checks out and only has numbers
                                if left_collection[0] == DataType::Boolean
                                    && self.check_collection(left_collection.clone())
                                {
                                    left_type = left_collection[0].clone();
                                } else {
                                    println!("Type Error: Non-boolean types in boolean operation");
                                    bin_type.push(DataType::Void);
                                    return bin_type;
                                }

                                right_collection = self.collect_types(right, right_collection);
                                // Continue only if the right expression checks out and only has numbers
                                if right_collection[0] == DataType::Boolean
                                    && self.check_collection(right_collection.clone())
                                {
                                    right_type = right_collection[0].clone();
                                } else {
                                    println!("Type Error: Non-boolean types in boolean operation");
                                    bin_type.push(DataType::Void);
                                    return bin_type;
                                }

                                if left_type == right_type {
                                    bin_type.push(DataType::Boolean);
                                } else {
                                    bin_type.push(DataType::Void);
                                }
                            }
                            _ => {
                                // Same logic as arithmetic operations, but returning bool
                                // Allow only boolean expressions with numeric expressions
                                left_collection = self.collect_types(left, left_collection);
                                // Continue only if the left expression checks out and only has numbers
                                if (left_collection[0] == DataType::Integer
                                    || left_collection[0] == DataType::Float)
                                    && self.check_collection(left_collection.clone())
                                {
                                    left_type = left_collection[0].clone();
                                } else {
                                    println!("Type Error: Non-numeric types in boolean comparison");
                                    bin_type.push(DataType::Void);
                                    return bin_type;
                                }

                                right_collection = self.collect_types(right, right_collection);
                                // Continue only if the right expression checks out and only has numbers
                                if (right_collection[0] == DataType::Integer
                                    || right_collection[0] == DataType::Float)
                                    && self.check_collection(right_collection.clone())
                                {
                                    right_type = right_collection[0].clone();
                                } else {
                                    println!("Type Error: Non-numeric types in boolean comparison");
                                    bin_type.push(DataType::Void);
                                    return bin_type;
                                }

                                if left_type == right_type {
                                    bin_type.push(DataType::Boolean);
                                } else {
                                    bin_type.push(DataType::Void);
                                }
                            }
                        }
                    }
                    _ => {}
                }
                return bin_type;
            }
            // WARNING: Array and Tuples share the collection of each expression,
            // which could be refactored if it weren't necessary to shortcircuit
            // the complete evaluation of this function if a type check fails
            Expresion::Array(elements) => {
                let mut arr_collection: Vec<DataType> = Vec::new();
                // Collect and validate the type of each expression in the array
                for element in elements {
                    let mut expr_coll: Vec<DataType> = Vec::new();
                    expr_coll = self.collect_types(element, expr_coll);
                    if self.check_collection(expr_coll.clone()) {
                        arr_collection.push(expr_coll[0].clone());
                    } else {
                        // Shortcircuit the evaluation if a type error is found
                        arr_collection.push(DataType::Void);
                        return arr_collection;
                    }
                }

                // Validate the type of the array contents
                if !self.check_collection(arr_collection.clone()) {
                    println!("Type Error: Mismatching types in array");
                    println!("{:?}", arr_collection);
                    return arr_collection;
                }

                // Push the array type with its contained type
                type_collection.push(DataType::Array(
                    Box::new(arr_collection[0].clone()),
                    elements.len() as i32,
                ));
            }
            // TODO: Tuples' types need to be validated as well
            Expresion::Tuple(elements) => {
                let mut tup_collection: Vec<DataType> = Vec::new();
                for element in elements {
                    // Validate each element in the tuple
                    let mut expr_coll: Vec<DataType> = Vec::new();
                    expr_coll = self.collect_types(element, expr_coll);
                    if self.check_collection(expr_coll.clone()) {
                        tup_collection.push(expr_coll[0].clone());
                    } else {
                        // Shortcircuit the evaluation if a type error is found
                        tup_collection.push(DataType::Void);
                        return tup_collection;
                    }
                }

                // Push the tuple type with its contained types
                type_collection.push(DataType::Tuple(tup_collection));
            }
            Expresion::Unary(op, expr) => {
                let mut expr_collection: Vec<DataType> = Vec::new();
                // Validate token type
                if &Token::Operator("-".to_string()) == op {
                    expr_collection = self.collect_types(expr, expr_collection);
                    // Return void if the type isn't a number
                    for data_type in expr_collection.clone() {
                        if data_type != DataType::Integer && data_type != DataType::Float {
                            println!("Type Error: Non-numeric type in unary operation");
                            expr_collection.push(DataType::Void);
                            return expr_collection;
                        }
                    }
                } else if &Token::Operator("!".to_string()) == op {
                    type_collection = self.collect_types(expr, type_collection);
                    // Return void if the type isn't a boolean
                    for data_type in type_collection.clone() {
                        if data_type != DataType::Boolean {
                            println!("Type Error: Non-boolean type in unary operation");
                            type_collection.push(DataType::Void);
                            return type_collection;
                        }
                    }
                } else {
                    type_collection.push(DataType::Void);
                    return type_collection;
                }
            }
            Expresion::Range(start, end, _) => {
                type_collection = self.collect_types(start, type_collection);
                type_collection = self.collect_types(end, type_collection);

                // Return void if the types aren't integers
                for data_type in type_collection.clone() {
                    if data_type != DataType::Integer {
                        println!("Type Error: Non-integer type in range");
                        type_collection.push(DataType::Void);
                        return type_collection;
                    }
                }
            }

            // Collect type of the actual terminal expression
            Expresion::Literal(literal) => match literal {
                Literal::Number(number) => match number {
                    Number::Integer(_) => {
                        type_collection.push(DataType::Integer);
                    }
                    Number::Float(_) => {
                        type_collection.push(DataType::Float);
                    }
                },
                Literal::String(_) => {
                    type_collection.push(DataType::String);
                }
                Literal::Boolean(_) => {
                    type_collection.push(DataType::Boolean);
                }
            },
            // TODO: Need to validate it's in the same scope as the expression
            // like var_declaration.scope_id <= var_use.scope_id -> True | This won't work, because that'd make it available for all further scopes
            Expresion::Identifier(id) => {
                // Collect the type of the identifier if it's a variable
                let var_type = self.collect_id_type(id);
                let param_type: DataType;

                // Validate the type of the identifier
                match var_type {
                    // If it's undefined, it's not a variable, so check if it's a param
                    DataType::Undefined => {
                        param_type = self.collect_param_type(id);

                        match param_type {
                            // If it's still undefined, it's not a variable or a param
                            DataType::Undefined => {
                                println!(
                                    "Type Error: Identifier '{}' not found in symbol table",
                                    id
                                );
                                type_collection.push(DataType::Void);
                            }
                            // If it's a param, push the param's type
                            _ => {
                                type_collection.push(param_type);
                            }
                        }
                    }
                    _ => {
                        type_collection.push(var_type);
                    }
                }
            }

            // Collect the type of the actual terminal expression, but need to validate innermost expressions
            Expresion::FnCall(name, args) => {
                // Validate if the function exists in the symbol table
                let fn_type = self.collect_id_type(name);

                // Push the function's type
                match fn_type {
                    DataType::Undefined => {
                        println!("Type Error: Function '{}' not found in symbol table", name);
                        type_collection.push(DataType::Void);
                    }
                    _ => {
                        // Validate the types of the arguments
                        if let Some(params) = self.table.get_params(name) {
                            let mut arg_types: Vec<DataType> = Vec::new();

                            for arg in args {
                                let mut arg_collection: Vec<DataType> = Vec::new();
                                arg_collection = self.collect_types(arg, arg_collection);
                                if !self.check_collection(arg_collection.clone()) {
                                    return arg_collection;
                                }
                                arg_types.push(arg_collection[0].clone());
                            }
                            // Validate the arguments match the function's parameters
                            for i in 0..params.len() {
                                if params[i] != arg_types[i] {
                                    println!("Type Error: Mismatching arguments in function call");
                                    type_collection.push(DataType::Void);
                                    return type_collection;
                                }
                            }

                            type_collection.push(fn_type);
                        }
                    }
                }
            }
            Expresion::Index(array, index) => {
                // Validate the index type
                let mut index_collection: Vec<DataType> = Vec::new();
                index_collection = self.collect_types(index, index_collection);

                if index_collection.len() == 1 && index_collection[0] == DataType::Integer {
                    // Get the type of the array, if it exists
                    if let Expresion::Identifier(id) = &**array {
                        let array_type = self.collect_id_type(id);
                        if let DataType::Array(data_type, _) = array_type {
                            type_collection.push(*data_type);
                        } else {
                            println!("Type Error: Identifier '{}' is not an array", id);
                            type_collection.push(DataType::Void);
                        }
                    }
                } else {
                    println!("Type Error: Non-integer type in array index");
                    type_collection.push(DataType::Void);
                    return type_collection;
                }
            }
            Expresion::TupleIndex(expr, index) => {
                // Get the ith type of the tuple, if it exists
                if let Expresion::Identifier(id) = &**expr {
                    let tup_type = self.collect_id_type(id);
                    if let DataType::Tuple(data_type) = tup_type {
                        type_collection.push(data_type[*index].clone());
                    } else {
                        println!("Type Error: Identifier '{}' is not an array", id);
                        type_collection.push(DataType::Void);
                    }
                }
            }
            Expresion::Member(expr, member) => {
                // If this is about tuples, then the previous match will handle it, right?
            }
        }
        type_collection
    }

    fn collect_id_type(&self, id: &str) -> DataType {
        // This function is used to get the type of a variable or function identifier,
        // which will return:
        // - The type of the variable or function
        // - Undefined if it isn't found

        // Get the symbol if its a variable
        let symbol = self.table.get_symbol(id);
        if let Some(symbol) = symbol {
            // Get the type if it's a variable, the rest'll get ignored
            match &symbol.kind {
                SymbolKind::Variable { data_type } => {
                    if let Some(data_type) = data_type {
                        return data_type.clone();
                    } else {
                        return DataType::Void;
                    }
                }
                SymbolKind::Function { data_type, .. } => {
                    if let Some(data_type) = data_type {
                        return data_type.clone();
                    }
                }
            }
        }
        DataType::Undefined
    }

    fn collect_param_type(&self, id: &String) -> DataType {
        // This function is used to get the type of a function parameter identifier,
        // which will return:
        // - The type of the parameter if it's a parameter
        // - Undefined if it isn't found

        // Get the symbol if its a function parameter
        let symbols = self.table.get_all_symbols();
        for symbol in symbols {
            // Check the parameters of the functions
            if let SymbolKind::Function {
                parameters,
                param_types,
                ..
            } = &symbol.kind
            {
                for (i, param) in parameters.iter().enumerate() {
                    if param == id {
                        return param_types[i].clone();
                    }
                }
            }
        }
        DataType::Undefined
    }

    fn check_collection(&self, type_collection: Vec<DataType>) -> bool {
        let mut data_type = &DataType::Void;

        // Check for different types in expression
        for (i, current_type) in type_collection.iter().enumerate() {
            if i == 0 {
                data_type = current_type;
            } else if data_type != current_type {
                return false;
            }
        }
        // TODO: This prints both errors, but it should only print the first one

        // Validate no Void type in expression
        if data_type == &DataType::Void {
            println!(
                "Type Error: Void type found in expression. Declare the value or use a valid type"
            );
            return false;
        }

        true
    }
}
