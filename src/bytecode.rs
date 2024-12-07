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
    println!("{:?}", visitor);
    code
  }

  pub fn optimize(&mut self, code: String) -> String {
    let mut optimized_code = String::new();
    let  lines :Vec<&str> = code.lines().collect();
    let mut index :usize = 0;
    
    // optimize;comparaciones con constantes 
  //   "EQ_CONST" => {
  //     let value = parts[1].parse::<i64>().unwrap();
  //     self.instructions.push(Instruction::EQconst(value));
  // }
  // "NEQ_CONST" => {
  //     let value = parts[1].parse::<i64>().unwrap();
  //     self.instructions.push(Instruction::NEQconst(value));
  // }
  // "GT_CONST" => {
  //     let value = parts[1].parse::<i64>().unwrap();
  //     self.instructions.push(Instruction::GTconst(value));
  // }
  // "LT_CONST" => {
  //     let value = parts[1].parse::<i64>().unwrap();
  //     self.instructions.push(Instruction::LTconst(value));
  // }
  // "GE_CONST" => {
  //     let value = parts[1].parse::<i64>().unwrap();
  //     self.instructions.push(Instruction::GEconst(value));
  // }
  // "LE_CONST" => {
  //     let value = parts[1].parse::<i64>().unwrap();
  //     self.instructions.push(Instruction::LEconst(value));
  // },

    while index < lines.len() {
      let line = lines[index];
      let parts: Vec<&str> = line.split_whitespace().collect();
      let instruction = parts[0];
      println!("{}",instruction);
      if instruction == "PUSH" {
        let value = parts[1].parse::<i64>().unwrap();
        let next_line = lines[index + 1];
        let next_parts: Vec<&str> = next_line.split_whitespace().collect();
        let next_instruction = next_parts[0];
        match next_instruction {
          "EQ" => {
            optimized_code.push_str(&format!("EQ_CONST {}\n", value));
            index += 2;
          },
          "NEQ" => {
            optimized_code.push_str(&format!("NEQ_CONST {}\n", value));
            index += 2;
          },
          "GT" => {
            optimized_code.push_str(&format!("GT_CONST {}\n", value));
            index += 2;
          },
          "LT" => {
            optimized_code.push_str(&format!("LT_CONST {}\n", value));
            index += 2;
          },
          "GE" => {
            optimized_code.push_str(&format!("GE_CONST {}\n", value));
            index += 2;
          },
          "LE" => {
            optimized_code.push_str(&format!("LE_CONST {}\n", value));
            index += 2;
          },
          // SUB_CONST
          "SUB" => {
            optimized_code.push_str(&format!("SUB_CONST {}\n", value));
            index += 2;
          },
          "ADD" => {
            optimized_code.push_str(&format!("ADD_CONST {}\n", value));
            index += 2;
          },


          _ => {
            optimized_code.push_str(&format!("{}\n", line));
            index += 1;
          }
        }
      } else {
        optimized_code.push_str(&format!("{}\n", line));
        index += 1;
      }
    }
    optimized_code
  }
}

#[derive(Debug, Clone)]
struct ByteVisitor {
  indent: usize,
  instructions_count: usize,
}

impl ByteVisitor {
  pub fn new(indent: usize) -> Self {
    Self { indent, instructions_count: 0 }
  }

  fn increment_count(&mut self) {
    self.instructions_count += 1;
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
      text.push_str(&format!("STORE_GLOBAL {}\n", name));
      self.increment_count();
    } else {
      text.push_str(&format!("PUSH 0\nSTORE_GLOBAL {}\n", name));
      self.increment_count();
      self.increment_count();
    }
    text
  }

  fn visit_assignment(&mut self, left: &Expresion, right: &Expresion) -> String {
    let mut text = String::new();
    text.push_str(&right.accept(self));
    match left {
      Expresion::Identifier(name) => {
        text.push_str(&format!("STORE_GLOBAL {}\n", name));
        self.increment_count();
      },
      Expresion::Index(array, index) => {
        let variable = array.accept(self);

        text.push_str(&variable);
        text.push_str(&index.accept(self));
        text.push_str("STORE_INDEX\n");
        self.increment_count();
      },

      exp => {
        text.push_str(&exp.accept(self));
      }
    };
    text
  }

  fn visit_if(&mut self, condition: &Expresion, then_branch: &Vec<Statement>, else_branch: &Option<Box<Statement>>, scope_id: u32) -> String {
    let mut text = String::new();
    let condition = condition.accept(self);


    if condition == "true" {
      let mut text_then = String::new();
      for statement in then_branch {
        text_then.push_str(&statement.accept(self));
      }
      text.push_str(&text_then);
      return text;
    }

    text.push_str(&condition);
    let mut text_then = String::new();
    for statement in then_branch {
      text_then.push_str(&statement.accept(self));
    }

    // block for else branch
    let mut text_else = String::new();
    if let Some(else_branch) = else_branch {
      text_else.push_str(&else_branch.accept(self));
      let counter = text_else.lines().count();
      text_then.push_str(&format!("JUMP {}\n", counter + self.instructions_count + 1));
      self.increment_count();
    }

    // let instr_count = text_then.lines().count();
    // println!("instr_count: {}", instr_count);
    println!("general_count: {}", self.instructions_count);
    text.push_str(&format!("JUMP_IF_FALSE {}\n",self.instructions_count+2));
    self.increment_count();
    text.push_str(&text_then);
    text.push_str(&text_else);

    text
  }

  fn visit_loop(&mut self, body: &Vec<Statement>, scope_id: u32) -> String {
    todo!()
  }

  fn visit_for(&mut self, variable: &String, iterable: &Expresion, body: &Vec<Statement>, scope_id: u32) -> String {
    let mut text = String::new();
    text.push_str(&iterable.accept(self));
    text.push_str("STORE_GLOBAL iter\n");
    self.increment_count();
    text.push_str(&format!("STORE_GLOBAL {}\n", variable));
    self.increment_count();
    let initial_for = self.instructions_count;
    let mut text_body = String::new();
    for statement in body {
      text_body.push_str(&statement.accept(self));
    }
    text.push_str(&text_body);
    text.push_str(&format!("LOAD_GLOBAL {}\n", variable));
    self.increment_count();
    text.push_str("PUSH 1\n");
    self.increment_count();
    text.push_str("ADD\n");
    self.increment_count();
    text.push_str(&format!("STORE_GLOBAL {}\n", variable));
    self.increment_count();
    text.push_str(&format!("LOAD_GLOBAL {}\n", variable));
    self.increment_count();
    text.push_str("LOAD_GLOBAL iter\n");
    self.increment_count();
    text.push_str("GT");
    self.increment_count();
    text.push_str(&format!("JUMP_IF_FALSE {}\n", initial_for  + 1));
    self.increment_count();
    text
  }



  // transfomar while code to bytecode
  fn visit_while(&mut self, condition: &Expresion, body: &Vec<Statement>, scope_id: u32) -> String {
    let mut text = String::new();
    let initial_while = self.instructions_count;
    text.push_str(&condition.accept(self));
    let condition_count = self.instructions_count;
    let mut text_body = String::new();
    for statement in body {
      text_body.push_str(&statement.accept(self));
    }
    text.push_str(&text_body);
    text.push_str(&condition.accept(self));
    text.push_str("NOT\n");
    text.push_str(&format!("JUMP_IF_FALSE {}\n", initial_while + 1));
    self.increment_count();
    text
  }

  fn visit_fn_declaration(&mut self, name: &String, params: &Vec<String>, body: &Vec<Statement>, scope_id: u32) -> String {
    let mut text = String::new();
    text.push_str(&format!("DEFINE_FUNC {}\n", name));
    self.increment_count();
    for param in params.iter().rev() {
      text.push_str(&format!("STORE_GLOBAL {}\n", param));
      self.increment_count();
    }
    for statement in body {
      text.push_str(&statement.accept(self));
    }
    text.push_str("END_FUNC\n");
    self.increment_count();
    text
  }

  fn visit_return(&mut self, value: &Option<Expresion>) -> String {
    let mut text = String::new();
    if let Some(value) = value {
      text.push_str(&value.accept(self));
    }
    text.push_str("RET\n");
    self.increment_count();
    text
  }

  fn visit_literal(&mut self, literal: &Literal) -> String {
    match literal {
      Literal::Number(number) => {
        match number {
          Number::Integer(value) => {
            self.increment_count();
            format!("PUSH {}\n", value)
          },
          Number::Float(value) => {
            self.increment_count();
            format!("PUSH {}\n", value)
          },
        }
      },
      Literal::Boolean(val) => val.to_string(),
      Literal::String(val) => {
        self.increment_count();
        format!("PUSH_STR \"{}\"\n", val)
      },
    }
  }

  fn visit_identifier(&mut self, identifier: &String) -> String {
    self.increment_count();
    format!("LOAD_GLOBAL {}\n", identifier)
  }

  fn visit_binary(&mut self, left: &Expresion, operator: &Token, right: &Expresion) -> String {
    let mut text = String::new();
    text.push_str(&left.accept(self));
    text.push_str(&right.accept(self));
    text.push_str(&format!("{}\n", &to_bytecode_op_bi(operator)));
    self.increment_count();
    text
  }

  fn visit_fn_call(&mut self, name: &String, args: &Vec<Expresion>) -> String {
    let mut text = String::new();
    for arg in args.iter().rev() {
      text.push_str(&arg.accept(self));
    }
    match name.as_str() {
      
      "readline" => text.push_str("CALL input\n"),
      _ =>     text.push_str(&format!("CALL {}\n", name))
    }


    self.increment_count();
    text
  }

  fn visit_array(&mut self, elements: &Vec<Expresion>) -> String {
     let mut text = String::new();
    for element in elements.iter().rev() {
      text.push_str(&element.accept(self));
    }
    text.push_str(&format!("NewArray {}\n", elements.len()));
    self.increment_count();
    text
  }

  fn visit_unary(&mut self, operator: &Token, operand: &Expresion) -> String {
    let mut text = String::new();
    text.push_str(&operand.accept(self));
    text.push_str(&format!("{}\n", &to_bytecode_op_un(operator)));
    self.increment_count();
    text
  }

  fn visit_range(&mut self, start: &Expresion, end: &Expresion, inclusive: bool) -> String {
    let mut text = String::new();
    text.push_str(&start.accept(self));
    text.push_str(&end.accept(self));
    text.push_str("NewRange\n");
    self.increment_count();
    text
  }

  fn visit_tuple(&mut self, elements: &Vec<Expresion>) -> String {
    todo!()
  }

  fn visit_index(&mut self, array: &Expresion, index: &Expresion) -> String {
    let mut text = String::new();
    text.push_str(&array.accept(self));
    text.push_str(&index.accept(self));
    text.push_str("LOAD_INDEX\n");
    self.increment_count();
    text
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
