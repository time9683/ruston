use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::{Add, Sub, Mul, Not, Neg};
use std::rc::Rc;


#[derive(Clone, Debug, PartialEq)]
enum Instruction {
    Add,
    Sub,
    Mul,
    Push(i64),
    PushStr(String),
    Pop,
    Pow,
    Call(String),
    LoadGlobal(String),
    StoreGlobal(String),
    Gt,
    Lt,
    Le,
    Ge,
    Eq,
    JumpIfFalse(usize),
    Jump(usize),
    And,
    Or,
    Neg,
    Not,
    DefFn(String),
    Ret,
    FnEnd,
    AddConst(i64),
    SubConst(i64),
    LeConst(i64),
    NewArray(i64),
    NewRange,
    LoadIndex,
    StoreIndex,
}


type MutableArray = Rc<RefCell<Vec<Value>>>;


#[derive(Clone, Debug)]
enum Value{
    Integer(i64),
    String(String),
    Array(MutableArray),
    Range(i64, i64),
    MemoryRef(String),
    // Iterator(i64, i64),
}








enum ValInMemory {
    // rf counter mutable 
    Array(MutableArray),
}






struct Memory {
    memory: HashMap<String, ValInMemory>,
    generate: usize
}


impl Memory {
    fn insert(&mut self, value: Vec<Value>) -> Value {
        let key = self.generate_key();
        self.memory.insert(key.clone(), ValInMemory::Array(Rc::new(RefCell::new(value))));
        Value::MemoryRef(key)
}
    fn get(&self, key: &str) -> &ValInMemory {
        self.memory.get(key).expect("Key not found")
    }

    fn get_value(&self, key: &str) -> Value {
        match self.get(key) {
            ValInMemory::Array(value) => Value::Array(value.clone()),
        }
    }

    fn get_mut(&mut self, key: &str) -> &mut ValInMemory {
        self.memory.get_mut(key).expect("Key not found")
    }

    fn get_value_mut(&mut self, key: &str) ->  MutableArray {
        match self.get_mut(key) {
            ValInMemory::Array(value) => value.clone(),
        }
    }

    // fn remove(&mut self, key: &str) {
    //     self.memory.remove(key);
    // }

    fn generate_key(&mut self) -> String {
        self.generate += 1;
        format!("__memory_{}", self.generate)
    }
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

impl Add for Value {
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

impl Sub for Value {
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

impl Mul for Value {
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
impl Add<i64> for Value {
    type Output = Value;

    fn add(self, other: i64) -> Value {
        match self {
            Value::Integer(a) => Value::Integer(a + other),
            _ => panic!("Invalid operation"),
        }
    }
}

impl Sub<i64> for Value {
    type Output = Value;

    fn sub(self, other: i64) -> Value {
        match self {
            Value::Integer(a) => Value::Integer(a - other),
            _ => panic!("Invalid operation"),
        }
    }
}

impl Mul<i64> for Value {
    type Output = Value;

    fn mul(self, other: i64) -> Value {
        match self {
            Value::Integer(a) => Value::Integer(a * other),
            _ => panic!("Invalid operation"),
        }
    }
}
impl Not for Value {
    type Output = Value;

    fn not(self) -> Value {
        match self {
            Value::Integer(a) => Value::Integer(!a),
            _ => panic!("Invalid operation"),
        }
    }
}

impl Neg for Value {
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
            Value::Array(values) => {
                write!(f, "[")?;
                for (i, value) in values.borrow().iter().enumerate() {
                    write!(f, "{}", value)?;
                    if i < values.borrow().len() - 1 {
                        write!(f, ", ")?;
                    }
                }
                write!(f, "]")
            },
            Value::Range(start, end) => {
                write!(f, "{}..{}", start, end)
            }
            Value::MemoryRef(key) => {
                write!(f, "{}", key)
            }
        }
    }
}

pub struct VM {
    stack: Vec<Value>,
    stack_call: [usize; 256],
    stack_frame: [HashMap<String, Value>; 256],
    // stack_frame: Vec<HashMap<String, Value>>,
    instructions: Vec<Instruction>,
    fn_table: HashMap<String,usize>,
    index: usize,
    pointer_call: usize,
    pointer_frame: usize,
    memory: Memory,
}

impl Default for VM {
    fn default() -> Self {
        VM::new()
    }
}

impl VM {
    pub fn new() -> VM {

        // let mut stack_frame: Vec<HashMap<String, Value>>   = Vec::with_capacity(256);
        // stack_frame.push(HashMap::with_capacity(2));

        let stack_frame: [HashMap<String, Value>; 256] = core::array::from_fn(|_| HashMap::with_capacity(2));

        VM {
            stack: Vec::with_capacity(1024),
            stack_call: [0; 256],
            stack_frame,
            instructions: Vec::with_capacity(4096),
            index: 0,
            fn_table: HashMap::with_capacity(256),
            pointer_call: 0,
            pointer_frame: 0,
            memory: Memory {
                memory: HashMap::with_capacity(256),
                generate: 0
            }
            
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
                    self.instructions.push(Instruction::Call(parts[1].to_string()));
                }
                "POW" => self.instructions.push(Instruction::Pow),
                "LOAD_GLOBAL" => {
                    self.instructions.push(Instruction::LoadGlobal(parts[1].to_string()));
                }
                "STORE_GLOBAL" => {
                    self.instructions.push(Instruction::StoreGlobal(parts[1].to_string()));
                }
                "GT" => self.instructions.push(Instruction::Gt),
                "JUMP_IF_FALSE" => {
                    let value = parts[1].parse::<usize>().unwrap();
                    self.instructions.push(Instruction::JumpIfFalse(value - 1));
                }
                "JUMP" => {
                    let value = parts[1].parse::<usize>().unwrap();
                    self.instructions.push(Instruction::Jump(value - 1));
                }
                "AND" => self.instructions.push(Instruction::And),
                "ADD_CONST" => {
                    let value = parts[1].parse::<i64>().unwrap();
                    self.instructions.push(Instruction::AddConst(value));
                }
                "SUB_CONST" => {
                    let value = parts[1].parse::<i64>().unwrap();
                    self.instructions.push(Instruction::SubConst(value));
                }
                "OR" => self.instructions.push(Instruction::Or),
                "LT" => self.instructions.push(Instruction::Lt),
                "LE" => self.instructions.push(Instruction::Le),
                "GE" => self.instructions.push(Instruction::Ge),
                "EQ" => self.instructions.push(Instruction::Eq),
                "NEG" => self.instructions.push(Instruction::Neg),
                "NOT" => self.instructions.push(Instruction::Not),
                "LE_CONST" => {
                    let value = parts[1].parse::<i64>().unwrap();
                    self.instructions.push(Instruction::LeConst(value));
                }
                "PUSH_STR" => {
                    let value = &parts[1..].join(" ");
                    let value = value.trim_matches('"').to_string();
                    self.instructions.push(Instruction::PushStr(value));
                },
                "DEFINE_FUNC" => {
                    self.instructions.push(Instruction::DefFn(parts[1].to_string()));
                },
                "RET" => self.instructions.push(Instruction::Ret),
                "END_FUNC" => self.instructions.push(Instruction::FnEnd),
                "NewArray" => {
                    let value = parts[1].parse::<i64>().unwrap();
                    self.instructions.push(Instruction::NewArray(value));
                },
                "NewRange" => {
                    self.instructions.push(Instruction::NewRange);
                },
                "LOAD_INDEX" => {
                    self.instructions.push(Instruction::LoadIndex);
                },
                "STORE_INDEX" => {
                    self.instructions.push(Instruction::StoreIndex);
                },
                _ => {
                    dbg!(parts);
                    panic!("Invalid instruction by");
                },
            }
        }
    }





    pub fn read_bytecode_file(&mut self, path: &str) {
        let source = std::fs::read_to_string(path).expect("Could not read file");
        self.parse_instruction_line(&source);
    }

    pub fn read_bytecode(&mut self, bytecode: &str) {
        self.parse_instruction_line(bytecode);
    }


    pub fn run(&mut self) {
        self.stack.clear();
        self.index = 0;
        self.pointer_call = 0;
        self.pointer_frame = 0;
        // self.stack_frame.clear();
        // self.stack_frame.push(HashMap::with_capacity(2));
        self.fn_table.clear();


        while self.index < self.instructions.len() {
            let instruction = &self.instructions[self.index];
            match instruction {
                Instruction::Add => {
                    let a = self.stack.pop().unwrap();
                    let b = self.stack.pop().unwrap();
                    self.stack.push(a + b);
                },
                Instruction::AddConst(value) => {
                    let a = self.stack.pop().unwrap();
                    self.stack.push( a + *value);
                },
                Instruction::Sub => {
                    let a = self.stack.pop().unwrap();
                    let b = self.stack.pop().unwrap();
                    self.stack.push(b - a);
                }
                Instruction::SubConst(value) => {
                    let a = self.stack.pop().unwrap();
                    self.stack.push( a - *value);
                },
                Instruction::Mul => {
                    let a = self.stack.pop().unwrap();
                    let b = self.stack.pop().unwrap();
                    self.stack.push(a * b);
                }
                Instruction::Push(value) => {
                    self.stack.push(Value::Integer(*value));
                }
                Instruction::Pop => {
                    self.stack.pop();
                }
                Instruction::Pow => {
                    let a = self.stack.pop().unwrap();
                    let b = self.stack.pop().unwrap();
                    self.stack.push(a.pow(&b));
                }
                Instruction::Call(name) => match name.as_str() {
                    "print" => {
                        let string_format = self.stack.pop().unwrap();
                        let values: Vec<Value> = self.stack.drain(..).rev().collect();
                        let mut value_format = String::new();
                        // in string format we have to replace the {} with the values
                        let mut index = 0;

                        if  values.is_empty(){
                            match string_format {
                                Value::MemoryRef(value) => {
                                    let value = self.memory.get_value(&value);
                                    print!("{}", value);    
                                
                                }
                                val => print!("{}", val)
                                
                            }
                            self.index += 1;
                            continue;
                        }


                        for c in string_format.to_string().chars() {
                            if c == '}'{
                                continue;
                            }


                            if c == '{' {
                                let value = values.get(index).unwrap_or_else(|| panic!("Value not found"));
                                value_format.push_str(&format!("{}", value));
                                index += 1;
                            } else {
                                value_format.push(c);
                            }
                        }


                        print!("{}", value_format);
                    }
                    "input" => {
                        if !self.stack.is_empty() {
                            let value = self.stack.pop().unwrap();
                            println!("{}", value);
                        }
                        let mut input = String::new();
                        std::io::stdin().read_line(&mut input).unwrap();
                        let value = input.trim().parse::<i64>().unwrap();
                        self.stack.push(Value::Integer(value));
                    },
                    "len" =>{

                        let value = self.stack.pop().unwrap();
                        if let Value::MemoryRef(key) = value  {

                            let array = self.memory.get_value(&key);
                            match array {
                                Value::Array(array) => {
                                    let array = array.borrow();
                                    self.stack.push(Value::Integer(array.len() as i64));
                                }
                                _ => panic!("Invalid len")
                            }
                        } else {
                            panic!("Invalid len")
                            








                            
                        }



                    }

                    _ => {

                        let is_tail_call = self.instructions.get(self.index + 1) == Some(&Instruction::Ret);
                        
                        let fn_instructions = self.fn_table.get(name).expect("Function not found");

                        if is_tail_call {
                            self.index = *fn_instructions;
                        } else {
                            self.pointer_frame += 1;
                        // self.stack_frame.push(HashMap::with_capacity(2));
                        // self.stack_call.push(self.index);
                        // optimization:
                        self.stack_call[self.pointer_call] = self.index;
                        self.pointer_call += 1;
                        // antes
                        self.index = *fn_instructions;
                        }
                    }
                    
                },
                Instruction::LoadGlobal(name) => {
                    // let value = self.stack_frame.last().unwrap().get(name).expect(format!("Variable {} not found", name).as_str());
                    let value = self.stack_frame.get(self.pointer_frame).unwrap().get(name)
                    .unwrap_or_else(|| panic!("Variable {} not found", name));
            
                    self.stack.push(value.clone());
                }
                Instruction::StoreGlobal(name) => {

                    let value = self.stack.pop().expect("Value not found in stack");
                    // self.stack_frame.last_mut().unwrap().insert(name.clone(), value);
                    self.stack_frame.get_mut(self.pointer_frame).unwrap().insert(name.clone(), value);
                }
                Instruction::Gt => {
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
                        self.index = *index;
                        continue;
                    }
                }
                Instruction::Jump(index) =>{ 
                    self.index = *index;
                    continue;
                },
                Instruction::And => {
                    let a = self.stack.pop().unwrap();
                    let b = self.stack.pop().unwrap();
                    self.stack
                        .push(if a != Value::Integer(0) && b != Value::Integer(0) {
                            Value::Integer(1)
                        } else {
                            Value::Integer(0)
                        });
                }
                Instruction::Or => {
                    let a = self.stack.pop().unwrap();
                    let b = self.stack.pop().unwrap();
                    self.stack
                        .push(if a != Value::Integer(0) || b != Value::Integer(0) {
                            Value::Integer(1)
                        } else {
                            Value::Integer(0)
                        });
                }
                Instruction::Lt => {
                    let a = self.stack.pop().unwrap();
                    let b = self.stack.pop().unwrap();
                    self.stack.push(if b < a {
                        Value::Integer(1)
                    } else {
                        Value::Integer(0)
                    });
                }
                Instruction::Le => {
                    let a = self.stack.pop().unwrap();
                    let b = self.stack.pop().unwrap();
                    self.stack.push(if b <= a {
                        Value::Integer(1)
                    } else {
                        Value::Integer(0)
                    });
                },
                Instruction::LeConst(value) => {
                    let a = self.stack.pop().unwrap();
                    self.stack.push(if a <= Value::Integer(*value) {
                        Value::Integer(1)
                    } else {
                        Value::Integer(0)
                    });
                },
                Instruction::Ge => {
                    let a = self.stack.pop().unwrap();
                    let b = self.stack.pop().unwrap();
                    self.stack.push(if b >= a {
                        Value::Integer(1)
                    } else {
                        Value::Integer(0)
                    });
                }
                Instruction::Eq => {
                    let a = self.stack.pop().unwrap();
                    let b = self.stack.pop().unwrap();
                    self.stack.push(if b == a {
                        Value::Integer(1)
                    } else {
                        Value::Integer(0)
                    });
                }
                Instruction::Neg => {
                    let a = self.stack.pop().unwrap();
                    self.stack.push(-a);
                }
                Instruction::Not => {
                    let a = self.stack.pop().unwrap();
                    // this have to invert the value
                    self.stack.push( if  a == Value::Integer(0) {
                        Value::Integer(1)
                    } else {
                        Value::Integer(0)
                    });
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
                Instruction::Ret => {
                    // self.index = self.stack_call.pop().unwrap();
                    // opt
                    if self.pointer_call > 0{
                        self.pointer_call -= 1;
                        self.index = self.stack_call[self.pointer_call];
                        self.pointer_frame -= 1;
                        // self.stack_frame.pop();
                    }
                    // here
                }
                Instruction::FnEnd => {
                    // self.index = self.stack_call.pop().unwrap();
                    // opt
                    self.pointer_call -= 1;
                    self.index = self.stack_call[self.pointer_call];
                    // here
                    self.pointer_frame -= 1;
                    // self.stack_frame.pop();
                },
                Instruction::NewArray(size) => {
                    let mut values = Vec::with_capacity(*size as usize);
                    for _ in 0..*size {
                        values.push(self.stack.pop().unwrap());
                    }

                    self.stack.push(self.memory.insert(values));
                },
                Instruction::NewRange => {
                    let end = self.stack.pop().unwrap();
                    let start = self.stack.pop().unwrap();

                    match (start,end) {
                        (Value::Integer(start), Value::Integer(end)) => {
                            self.stack.push(Value::Range(start, end));
                        }
                        _ => panic!("Invalid range")
                        
                    }
                },
                Instruction::LoadIndex => {
                    let index = self.stack.pop().unwrap();
                    let array_ref = self.stack.pop().unwrap();  
                    let index = match index {
                        Value::Integer(index) => index,
                        _ => panic!("Invalid index")
                    };
                    match array_ref {
                        Value::MemoryRef(key) => {
                            let array = self.memory.get_value(&key);
                            match array {
                                Value::Array(array) => {
                                    let array = array.borrow();
                                    self.stack.push(array[index as usize].clone());
                                }
                                _ => panic!("Invalid index")
                            }
                        }
                        _ => panic!("Invalid index")
                    }
                },
                Instruction::StoreIndex => {
                    let index = self.stack.pop().unwrap();
                    let array_ref = self.stack.pop().unwrap();
                    let value = self.stack.pop().unwrap();
                    let index = match index {
                        Value::Integer(index) => index,
                        _ => panic!("Invalid index")
                    };


                    match array_ref {
                        Value::MemoryRef(key) => {
                            let  array = self.memory.get_value_mut(&key);
                            let mut array = array.borrow_mut();
                            array[index as usize] = value;

                        },
                _ => panic!("Invalid index")
            }
        }
            }
            self.index += 1;
        }
    }
}


impl From<String> for VM {
    fn from(path: String) -> Self {
        let mut vm = VM::new();
        vm.read_bytecode_file(&path);
        vm
    }
}

impl From<&str> for VM {
    fn from(bytecode: &str) -> Self {
        let mut vm = VM::new();
        vm.read_bytecode(bytecode);
        vm
    }
}