use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
enum Instruction {
    Add,
    Sub,
    Mul,
    Push(i64),
    PushStr(String),
    Pop,
    Pow,
    CALL(String),
    LoadGlobal(String),
    StoreGlobal(String),
    GT,
    LT,
    LE,
    GE,
    EQ,
    JumpIfFalse(usize),
    Jump(usize),
    AND,
    OR,
    NEG,
    NOT,
    DefFn(String),
    RET,
    FnEnd
}

#[derive(Clone, Debug)]
enum Value {
    Integer(i64),
    String(String),
}

impl Value {
    fn pow(&self, other: &Value) -> Value {
        match self {
            Value::Integer(a) => match other {
                Value::Integer(b) => Value::Integer(a.pow(*b as u32)),
                _ => panic!("Invalid operation"),
            },
            _ => panic!("Invalid operation"),
        }
    }
}

impl std::ops::Add for Value {
    type Output = Value;

    fn add(self, other: Value) -> Value {
        match self {
            Value::Integer(a) => match other {
                Value::Integer(b) => Value::Integer(a + b),
                _ => panic!("Invalid operation"),
            },
            _ => panic!("Invalid operation"),
        }
    }
}

impl std::ops::Sub for Value {
    type Output = Value;

    fn sub(self, other: Value) -> Value {
        match self {
            Value::Integer(a) => match other {
                Value::Integer(b) => Value::Integer(a - b),
                _ => panic!("Invalid operation"),
            },
            _ => panic!("Invalid operation"),
        }
    }
}

impl std::ops::Mul for Value {
    type Output = Value;

    fn mul(self, other: Value) -> Value {
        match self {
            Value::Integer(a) => match other {
                Value::Integer(b) => Value::Integer(a * b),
                _ => panic!("Invalid operation"),
            },
            _ => panic!("Invalid operation"),
        }
    }
}

impl std::ops::Not for Value {
    type Output = Value;

    fn not(self) -> Value {
        match self {
            Value::Integer(a) => Value::Integer(!a),
            _ => panic!("Invalid operation"),
        }
    }
}

impl std::ops::Neg for Value {
    type Output = Value;

    fn neg(self) -> Value {
        match self {
            Value::Integer(a) => Value::Integer(-a),
            _ => panic!("Invalid operation"),
        }
    }
}

impl std::cmp::PartialEq for Value {
    fn eq(&self, other: &Value) -> bool {
        match self {
            Value::Integer(a) => match other {
                Value::Integer(b) => a == b,
                _ => panic!("Invalid operation"),
            },
            _ => panic!("Invalid operation"),
        }
    }
}

impl std::cmp::PartialOrd for Value {
    fn partial_cmp(&self, other: &Value) -> Option<std::cmp::Ordering> {
        match self {
            Value::Integer(a) => match other {
                Value::Integer(b) => a.partial_cmp(b),
                _ => panic!("Invalid operation"),
            },
            _ => panic!("Invalid operation"),
        }
    }
}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Value::Integer(value) => write!(f, "{}", value),
            Value::String(value) => write!(f, "{}", value),
        }
    }
}

pub struct VM {
    stack: Vec<Value>,
    stack_call: Vec<usize>,
    stack_frame: Vec<HashMap<String, Value>>,
    instructions: Vec<Instruction>,
    global_variables: HashMap<String, Value>,
    fn_table: HashMap<String,usize>,
    index: usize,
}

impl VM {
    pub fn new() -> VM {

        let mut stack_frame: Vec<HashMap<String, Value>>   = Vec::new();
        stack_frame.push(HashMap::new());

        VM {
            stack: Vec::with_capacity(1024),
            stack_call: Vec::with_capacity(256),
            stack_frame: stack_frame,
            instructions: Vec::with_capacity(4096),
            global_variables: HashMap::with_capacity(256),
            index: 0,
            fn_table: HashMap::with_capacity(256),
        }
    }

    fn parse_instruction_line(&mut self, source: &str) {
        for line in source.lines() {
            let parts = line.split_whitespace().collect::<Vec<&str>>();
            match parts[0] {
                "ADD" => self.instructions.push(Instruction::Add),
                "SUB" => self.instructions.push(Instruction::Sub),
                "MUL" => self.instructions.push(Instruction::Mul),
                "PUSH" => {
                    let value = parts[1].parse::<i64>().unwrap();
                    self.instructions.push(Instruction::Push(value));
                }
                "POP" => self.instructions.push(Instruction::Pop),
                "CALL" => {
                    self.instructions.push(Instruction::CALL(parts[1].to_string()));
                }
                "POW" => self.instructions.push(Instruction::Pow),
                "LOAD_GLOBAL" => {
                    self.instructions.push(Instruction::LoadGlobal(parts[1].to_string()));
                }
                "STORE_GLOBAL" => {
                    self.instructions.push(Instruction::StoreGlobal(parts[1].to_string()));
                }
                "GT" => self.instructions.push(Instruction::GT),
                "JUMP_IF_FALSE" => {
                    let value = parts[1].parse::<usize>().unwrap();
                    self.instructions.push(Instruction::JumpIfFalse(value));
                }
                "JUMP" => {
                    let value = parts[1].parse::<usize>().unwrap();
                    self.instructions.push(Instruction::Jump(value));
                }
                "AND" => self.instructions.push(Instruction::AND),
                "OR" => self.instructions.push(Instruction::OR),
                "LT" => self.instructions.push(Instruction::LT),
                "LE" => self.instructions.push(Instruction::LE),
                "GE" => self.instructions.push(Instruction::GE),
                "EQ" => self.instructions.push(Instruction::EQ),
                "NEG" => self.instructions.push(Instruction::NEG),
                "NOT" => self.instructions.push(Instruction::NOT),
                "PUSH_STR" => {
                    let value = &parts[1..].join(" ");
                    let value = value.trim_matches('"').to_string();
                    self.instructions.push(Instruction::PushStr(value));
                },
                "DEFINE_FUNC" => {
                    self.instructions.push(Instruction::DefFn(parts[1].to_string()));
                },
                "RET" => self.instructions.push(Instruction::RET),
                "END_FUNC" => self.instructions.push(Instruction::FnEnd),
                _ => {
                    dbg!(parts);
                    panic!("Invalid instruction by");
                },
            }
        }
    }

    pub fn from_bytecode(&mut self, bytecode: &str) {
        self.parse_instruction_line(bytecode);
    }

    pub fn read_bytecode_file(&mut self, path: &str) {
        let source = std::fs::read_to_string(path).expect("Could not read file");
        self.parse_instruction_line(&source);
    }

    pub fn run(&mut self) {
        while self.index < self.instructions.len() {
            let instruction = &self.instructions[self.index];
            match instruction {
                Instruction::Add => {
                    let a = self.stack.pop().unwrap();
                    let b = self.stack.pop().unwrap();
                    self.stack.push(a + b);
                }
                Instruction::Sub => {
                    let a = self.stack.pop().unwrap();
                    let b = self.stack.pop().unwrap();
                    self.stack.push(b - a);
                }
                Instruction::Mul => {
                    let a = self.stack.pop().unwrap();
                    let b = self.stack.pop().unwrap();
                    self.stack.push(a * b);
                }
                Instruction::Push(value) => {
                    self.stack.push(Value::Integer(value.clone()));
                }
                Instruction::Pop => {
                    self.stack.pop();
                }
                Instruction::Pow => {
                    let a = self.stack.pop().unwrap();
                    let b = self.stack.pop().unwrap();
                    self.stack.push(a.pow(&b));
                }
                Instruction::CALL(name) => match name.as_str() {
                    "print" => {
                        let value = self.stack.pop().unwrap();
                        println!("{}", value);
                    }
                    "input" => {
                        if self.stack.len() > 0 {
                            let value = self.stack.pop().unwrap();
                            println!("{}", value);
                        }
                        let mut input = String::new();
                        std::io::stdin().read_line(&mut input).unwrap();
                        let value = input.trim().parse::<i64>().unwrap();
                        self.stack.push(Value::Integer(value));
                    }

                    _ => {
                        let fn_instructions = self.fn_table.get(name).expect("Function not found").clone();
                        self.stack_frame.push(HashMap::new());
                        self.stack_call.push(self.index);
                        self.index = fn_instructions;
                    }
                },
                Instruction::LoadGlobal(name) => {
                    let value = self.stack_frame.last().unwrap().get(name).expect(format!("Variable {} not found", name).as_str());
                    self.stack.push(value.clone());
                }
                Instruction::StoreGlobal(name) => {

                    let value = self.stack.pop().expect("Value not found in stack");
                    self.stack_frame.last_mut().unwrap().insert(name.clone(), value);
                }
                Instruction::GT => {
                    let a = self.stack.pop().unwrap();
                    let b = self.stack.pop().unwrap();
                    self.stack.push(if b > a {
                        Value::Integer(1)
                    } else {
                        Value::Integer(0)
                    });
                }
                Instruction::JumpIfFalse(index) => {
                    let value = self.stack.pop().unwrap();
                    if value == Value::Integer(0) {
                        self.index = *index + self.index
                    }
                }
                Instruction::Jump(index) => self.index = *index + self.index,
                Instruction::AND => {
                    let a = self.stack.pop().unwrap();
                    let b = self.stack.pop().unwrap();
                    self.stack
                        .push(if a != Value::Integer(0) && b != Value::Integer(0) {
                            Value::Integer(1)
                        } else {
                            Value::Integer(0)
                        });
                }
                Instruction::OR => {
                    let a = self.stack.pop().unwrap();
                    let b = self.stack.pop().unwrap();
                    self.stack
                        .push(if a != Value::Integer(0) || b != Value::Integer(0) {
                            Value::Integer(1)
                        } else {
                            Value::Integer(0)
                        });
                }
                Instruction::LT => {
                    let a = self.stack.pop().unwrap();
                    let b = self.stack.pop().unwrap();
                    self.stack.push(if b < a {
                        Value::Integer(1)
                    } else {
                        Value::Integer(0)
                    });
                }
                Instruction::LE => {
                    let a = self.stack.pop().unwrap();
                    let b = self.stack.pop().unwrap();
                    self.stack.push(if b <= a {
                        Value::Integer(1)
                    } else {
                        Value::Integer(0)
                    });
                }
                Instruction::GE => {
                    let a = self.stack.pop().unwrap();
                    let b = self.stack.pop().unwrap();
                    self.stack.push(if b >= a {
                        Value::Integer(1)
                    } else {
                        Value::Integer(0)
                    });
                }
                Instruction::EQ => {
                    let a = self.stack.pop().unwrap();
                    let b = self.stack.pop().unwrap();
                    self.stack.push(if b == a {
                        Value::Integer(1)
                    } else {
                        Value::Integer(0)
                    });
                }
                Instruction::NEG => {
                    let a = self.stack.pop().unwrap();
                    self.stack.push(-a);
                }
                Instruction::NOT => {
                    let a = self.stack.pop().unwrap();
                    // this have to invert the value
                    self.stack.push(!a);
                }
                Instruction::PushStr(value) => {
                    self.stack.push(Value::String(value.clone()));
                },
                Instruction::DefFn(name) => {
                    let  fn_instructions = self.index;
                    while self.instructions[self.index] != Instruction::FnEnd {
                        self.index += 1;
                    }
                    self.fn_table.insert(name.clone(), fn_instructions);
                },
                Instruction::RET => {
                    self.index = self.stack_call.pop().unwrap();
                    self.stack_frame.pop();
                }
                Instruction::FnEnd => {
                    self.index = self.stack_call.pop().unwrap();
                    self.stack_frame.pop();
                }
            }
            self.index += 1;
        }
    }
}

