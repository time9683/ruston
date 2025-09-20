use crate::lexer::{Number, Token};
use crate::sintax::*;

// Literal {
//   Number(Number),
//   String(String),
//   Boolean(bool),
// }

// pub enum Expresion {
//   Literal(Literal),
//   Identifier(String),
//   Binary(Box<Expresion>, Token, Box<Expresion>),
//   FnCall(String, Vec<Expresion>),
//   Tuple(Vec<Expresion>),
//   Array(Vec<Expresion>),
//   Index(Box<Expresion>, Box<Expresion>),
//   Member(Box<Expresion>, String),
//   TupleIndex(Box<Expresion>, usize),
//   Unary(Token, Box<Expresion>),
//   Range(Box<Expresion>, Box<Expresion>, bool), // bool indica si es inclusivo
// }

// pub enum Statement {
// ExpressionStatement(Expresion),
// Declaration(String, Option<Expresion>),
// Assignment(Expresion, Expresion),
// If(Expresion, Vec<Statement>, Option< Box<Statement>>, u32),
// Loop(Vec<Statement>, u32),
// For(String,Expresion,Vec<Statement>, u32),
// FnDeclaration(String, Vec<String>, Vec<Statement>, u32),
// Return(Option<Expresion>),
// }

pub trait Visitor {
    fn visit_expression_statement(&mut self, expression: &Expresion) -> String;
    fn visit_declaration(&mut self, name: &str, value: &Option<Expresion>) -> String;
    fn visit_assignment(&mut self, left: &Expresion, right: &Expresion) -> String;
    fn visit_if(
        &mut self,
        condition: &Expresion,
        then_branch: &[Statement],
        else_branch: &Option<Box<Statement>>,
        scope_id: u32,
    ) -> String;
    fn visit_loop(&mut self, body: &[Statement], scope_id: u32) -> String;
    fn visit_for(
        &mut self,
        variable: &str,
        iterable: &Expresion,
        body: &[Statement],
        scope_id: u32,
    ) -> String;
    fn visit_fn_declaration(
        &mut self,
        name: &str,
        params: &[String],
        body: &[Statement],
        scope_id: u32,
    ) -> String;
    fn visit_return(&mut self, value: &Option<Expresion>) -> String;
    fn visit_while(&mut self, condition: &Expresion, body: &[Statement], scope_id: u32) -> String;

    fn visit_literal(&mut self, literal: &Literal) -> String;
    fn visit_identifier(&mut self, identifier: &str) -> String;
    fn visit_binary(&mut self, left: &Expresion, operator: &Token, right: &Expresion) -> String;
    fn visit_fn_call(&mut self, name: &str, args: &[Expresion]) -> String;
    fn visit_array(&mut self, elements: &[Expresion]) -> String;
    fn visit_unary(&mut self, operator: &Token, operand: &Expresion) -> String;
    fn visit_range(&mut self, start: &Expresion, end: &Expresion, inclusive: bool) -> String;
    fn visit_tuple(&mut self, elements: &[Expresion]) -> String;
    fn visit_index(&mut self, array: &Expresion, index: &Expresion) -> String;
    fn visit_member(&mut self, object: &Expresion, member: &str) -> String;
    fn visit_tuple_index(&mut self, tuple: &Expresion, index: usize) -> String;
    fn visit_repeat(&mut self, element: &Expresion, times: &Expresion) -> String;

    fn visit_number(&mut self, number: &Number) -> String;
    fn visit_string(&mut self, string: &str) -> String;
    fn visit_boolean(&mut self, boolean: &bool) -> String;
}

pub trait Visitable {
    fn accept(&self, visitor: &mut dyn Visitor) -> String;
}
