use crate::sintax::{Statement, Expresion, Literal};
use crate::table::SymbolTable;
use crate::visitor::{Visitable, Visitor};
use crate::lexer::{Token, Number};

#[derive(Debug)]
pub struct Bytecode {
  programng: Vec<Statement>,
  indent: usize,
  generated_code: String,
}

impl Bytecode {
  pub fn new(program: Vec<Statement>) -> Self {
    Self {
      programng: program,
      indent: 0,
      generated_code: String::new(),
    }
  }

  pub fn generate(&mut self) -> String {
    let mut code = String::new();
    let mut visitor = ByteVisitor::new(self.indent);
    for statement in &mut self.programng {
      let generate = statement.accept(&mut visitor);
      code.push_str(&generate);
    }
    code
  }
}

#[derive(Debug, Clone)]
struct ByteVisitor {
  indent: usize,
}

impl ByteVisitor {
  pub fn new(indent: usize) -> Self {
    Self { indent }
  }


}

impl Visitor for ByteVisitor {
    fn visit_expression_statement(&mut self, expression: &Expresion) -> String {
        expression.accept(self)
    }

    fn visit_declaration(&mut self, name: &String, value: &Option<Expresion>) -> String {
        let mut text = String::new();
        if let Some(value) = value {
          text.push_str(&value.accept(self));
          text.push_str(&format!("STORE_GLOBAL {}\n",name));
        }else{
          text.push_str(&format!("PUSH 0\nSTORE_GLOBAL {}",name));
        }
        text
    }

    fn visit_assignment(&mut self, left: &Expresion, right: &Expresion) -> String {
        todo!()
    }

    fn visit_if(&mut self, condition: &Expresion, then_branch: &Vec<Statement>, else_branch: &Option<Box<Statement>>, scope_id: u32) -> String {
        let mut text = String::new();

      let condition = condition.accept(self);

      // else_branch
      if condition == "true"{

        let mut text_then = String::new();
        for statement in then_branch {
          text_then.push_str(&statement.accept(self));
        }
        text.push_str(&text_then);
        return text
      }




        text.push_str(&condition);


        let mut text_then = String::new();
        for statement in then_branch {
          text_then.push_str(&statement.accept(self));
        }


        let mut text_else = String::new();
        if let Some(else_branch) = else_branch {
          text_else.push_str(&else_branch.accept(self));
          let counter = text_else.lines().count();
          text_then.push_str(&format!("JUMP {}\n",counter));
          
        }


        let  intruns_count = text_then.lines().count();
        text.push_str(&format!("JUMP_IF_FALSE {}\n",intruns_count));
        text.push_str(&text_then);

        text.push_str(&text_else);



        text
    }

    fn visit_loop(&mut self, body: &Vec<Statement>, scope_id: u32) -> String {
        todo!()
    }

    fn visit_for(&mut self, variable: &String, iterable: &Expresion, body: &Vec<Statement>, scope_id: u32) -> String {
        todo!()
    }

    fn visit_fn_declaration(&mut self, name: &String, params: &Vec<String>, body: &Vec<Statement>, scope_id: u32) -> String {
        let mut text = String::new();
        text.push_str(&format!("DEFINE_FUNC {}\n",name));
        for param in params.iter().rev() {
          text.push_str(&format!("STORE_GLOBAL {}\n",param));
        }
        for statement in body {
          text.push_str(&statement.accept(self));
        }
        text.push_str("END_FUNC\n");
        text
    }

    fn visit_return(&mut self, value: &Option<Expresion>) -> String {
      let mut text = String::new();
      if let Some(value) = value {
        text.push_str(&value.accept(self));
      }
      text.push_str("RET\n");
      text
    }

    fn visit_literal(&mut self, literal: &Literal) -> String {
        match literal {
            Literal::Number(number) =>{
              match number {
                Number::Integer(value) => format!("PUSH {}\n",value) ,
                Number::Float(value) => format!("PUSH {}\n",value),     
              }
            },
            Literal::Boolean(val) => val.to_string(),
            Literal::String(val) => format!("PUSH_STR \"{}\"\n",val),
        }
    }

    fn visit_identifier(&mut self, identifier: &String) -> String {
        format!("LOAD_GLOBAL {}\n",identifier)
    }

    fn visit_binary(&mut self, left: &Expresion, operator: &Token, right: &Expresion) -> String {
          let mut text = String::new();
          text.push_str(&left.accept(self));
          text.push_str(&right.accept(self));
          text.push_str(&format!("{}\n",&to_bytecode_op_bi(operator)));
          text
    }

    fn visit_fn_call(&mut self, name: &String, args: &Vec<Expresion>) -> String {
            match name.as_str() {
            "print" => {
              let mut text = String::new();
              for arg in args {
              text.push_str(&arg.accept(self));
              }
              text.push_str("CALL print\n");
              text
            },
            "readline" => {
              let mut text = String::new();
              for arg in args {
              text.push_str(&arg.accept(self));
              }
              text.push_str("CALL input\n");
              text
            },

            _ => {
              let mut text = String::new();
              for arg in args {
              text.push_str(&arg.accept(self));
              }
              text.push_str(&format!("CALL {}\n",name));
              text
            }
          }

    }

    fn visit_array(&mut self, elements: &Vec<Expresion>) -> String {
        todo!()
    }

    fn visit_unary(&mut self, operator: &Token, operand: &Expresion) -> String {
        
        let mut text = String::new();
        text.push_str(&operand.accept(self));
        text.push_str(&format!("{}\n",&to_bytecode_op_un(operator)));
        text
    }

    fn visit_range(&mut self, start: &Expresion, end: &Expresion, inclusive: bool) -> String {
        todo!()
    }

    fn visit_tuple(&mut self, elements: &Vec<Expresion>) -> String {
        todo!()
    }

    fn visit_index(&mut self, array: &Expresion, index: &Expresion) -> String {
        todo!()
    }

    fn visit_member(&mut self, object: &Expresion, member: &String) -> String {
        todo!()
    }

    fn visit_tuple_index(&mut self, tuple: &Expresion, index: usize) -> String {
        todo!()
    }

    fn visit_number(&mut self, number: &Number) -> String {
        todo!()
    }

    fn visit_string(&mut self, string: &String) -> String {
        todo!()
    }

    fn visit_boolean(&mut self, boolean: &bool) -> String {
        todo!()
    }
}



fn to_bytecode_op_bi(operator: &Token) -> String {
  match operator.to_string().as_str() {
    "+" => "ADD".to_string(),
    "-" => "SUB".to_string(),
    "*" => "MUL".to_string(),
    "/" => "DIV".to_string(),
    "**" => "POW".to_string(),
    ">" => "GT".to_string(),
    "<" => "LT".to_string(),
    "<=" => "LE".to_string(),
    ">=" => "GE".to_string(),
    "==" => "EQ".to_string(),
    "!=" => "NEQ".to_string(),
    "||" => "OR".to_string(),
    "&&" => "AND".to_string(),
    _ => panic!("Invalid operator"),
  }
}

fn to_bytecode_op_un(operator: &Token) -> String {
  match operator.to_string().as_str() {
    "!" => "NOT".to_string(),
    "-" => "NEG".to_string(),
    _ => panic!("Invalid operator"),
  }
}