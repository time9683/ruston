use std::collections::HashMap;
use std::ops::{Add, Mul, Neg, Not, Sub};
use std::process::exit;
#[derive(Clone, Debug, PartialEq)]
enum InstructionKind {
    Add,
    Sub,
    Mul,
    Push { value: i64 },
    PushStr { value: String },
    Pop,
    Pow,
    Call { index: usize },
    LoadGlobal { index: usize },
    StoreGlobal { index: usize },
    Gt,
    Lt,
    Le,
    Ge,
    Eq,
    Neq,
    JumpIfFalse { index: usize },
    Jump { index: usize },
    And,
    Or,
    Neg,
    Not,
    DefFn { index: usize },
    Ret,
    Retl { index: usize },
    FnEnd,
    AddConst { value: i64 },
    SubConst { value: i64 },
    LeConst { value: i64 },
    EqConst { value: i64 },
    NewArray { size: i64 },
    NewRange,
    LoadIndex,
    StoreIndex,
    NewTuple,
    Repeat,
    StoreGlobalDup { index: usize },
    NeqConst { value: i64 },
    Eof
}

struct Instruction {
    kind: InstructionKind,
    bytecode: usize,
}


impl Instruction {
    fn new(kind: InstructionKind, bytecode: usize) -> Instruction {
        Instruction { kind, bytecode }
    }

    fn opcode(&self) -> usize {
        self.bytecode
    }
}


type MutableArray = Vec<Value>;
type MutableTuple = HashMap<i64, Value>;

#[derive(Clone, Debug)]
enum Value{
    Integer(i64),
    String(String),
    Range(i64, i64),
    MemoryRef(String),
    // Iterator(i64, i64),
}

#[derive(Clone, Debug)]
enum ValInMemory {
    // rf counter mutable
    Array(MutableArray),
    Tuple(MutableTuple),
}

struct Memory {
    memory: HashMap<String, ValInMemory>,
    generate: usize,
}

impl Memory {

    fn new(capacity: usize) -> Memory {
        Memory {
            memory: HashMap::with_capacity(capacity),
            generate: 0,
        }
    }


    fn insert(&mut self, value: ValInMemory) -> Value {
        let key = self.generate_key();
        self.memory.insert(
            key.clone(),
                value
        );
        Value::MemoryRef(key)
    }
    fn get(&self, key: &str) -> &ValInMemory {
        self.memory.get(key).expect("Key not found")
    }

    fn get_value(&self, key: &str) -> &ValInMemory {
        self.get(key) 
    }

    fn get_mut(&mut self, key: &str) -> &mut ValInMemory {
        self.memory.get_mut(key).expect("Key not found")
    }

    fn get_value_mut(&mut self, key: &str) -> &mut ValInMemory {
         self.get_mut(key)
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
    // inline
    #[inline]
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
        match (self,other){
                 (Value::Integer(a), Value::Integer(b)) => Value::Integer(a + b),
                _ => panic!("Invalid operation"),
        }
    }
}

impl Sub for Value {
    type Output = Value;

    fn sub(self, other: Value) -> Value {
        match (self,other){
                 (Value::Integer(a), Value::Integer(b)) => Value::Integer(a - b),
                _ => panic!("Invalid operation"),
        }
    }
}

impl Mul for Value {
    type Output = Value;

    fn mul(self, other: Value) -> Value {
        match (self,other){
                 (Value::Integer(a), Value::Integer(b)) => Value::Integer(a * b),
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

// impl std::fmt::Display for Value {
//     fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
//         match self {
//             Value::Integer(value) => write!(f, "{}", value),
//             Value::String(value) => write!(f, "{}", value),
//             Value::Array(values) => {
//                 write!(f, "[")?;
//                 for (i, value) in values.borrow().iter().enumerate() {
//                     write!(f, "{}", value)?;
//                     if i < values.borrow().len() - 1 {
//                         write!(f, ", ")?;
//                     }
//                 }
//                 write!(f, "]")
//             },
//             Value::Range(start, end) => {
//                 write!(f, "{}..{}", start, end)
//             }
//             Value::MemoryRef(key) => {
//                 write!(f, "{}", key)
//             }
//         }
//     }
// }

impl Value {
    fn to_string(&self, memory: &Memory) -> String {
        match self {
            Value::Integer(value) => value.to_string(),
            Value::String(value) => value.clone(),
            // Value::Array(values) => {
            //     let values = values.borrow();
            //     let values = values
            //         .iter()
            //         .map(|value| value.to_string(memory))
            //         .collect::<Vec<String>>()
            //         .join(", ");
            //     format!("[{}]", values)
            // }
            Value::Range(start, end) => {
                format!("{}..{}", start, end)
            }
            Value::MemoryRef(key) => {
                let value = memory.get_value(key);
                match value {
                    ValInMemory::Array(array) => {
                        let values = array
                            .iter()
                            .map(|value| value.to_string(memory))
                            .collect::<Vec<String>>()
                            .join(", ");
                        format!("[{}]", values)
                    }
                    ValInMemory::Tuple(tuple) => {
                        let mut sorted_values = tuple.iter().collect::<Vec<(&i64, &Value)>>();
                        sorted_values.sort_by_key(|&(key, _)| key);
                        let values = sorted_values
                            .iter()
                            .map(|(_, value)| value.to_string(memory))
                            .collect::<Vec<String>>()
                            .join(", ");
                        format!("({})", values)
                    }
                    
                }
            }
        }
    }
}

// a array that content varibles values, don't use hashmap
type VariableStack  =  Vec<Option<Value>>;

pub struct VM {
    stack: Vec<Value>,
    stack_call: [usize; 256],
    stack_frame: Vec<VariableStack>,
    // stack_frame: Vec<HashMap<String, Value>>,
    instructions: Vec<Instruction>,
    fn_table: [usize; 256],
    index: usize,
    pointer_call: usize,
    pointer_frame: usize,
    memory: Memory,
    intructions_handlers: [fn(&mut Self); 39],
    // chache_fn: (usize, usize),
}

impl Default for VM {
    fn default() -> Self {
        VM::new()
    }
}

impl VM {
    pub fn new() -> VM {
        // let stack_frame: [VariableStack; 256] = core::array::from_fn(|_| vec![None; 256]);
        let stack_frame:Vec<VariableStack> = vec![vec![None; 256]; 256];

        VM {
            stack: Vec::with_capacity(1024),
            stack_call: [0; 256],
            stack_frame,
            instructions: Vec::with_capacity(4096),
            index: 0,
            fn_table: [0; 256],
            pointer_call: 0,
            pointer_frame: 0,
            memory: Memory::new(1024),
            // chache_fn: (0, 0),
            intructions_handlers: [Self::handle_add,                // 0
                Self::handle_sub,                // 1
                Self::handle_mul,                // 2
                Self::handle_push,               // 3
                Self::handle_pop,                // 4
                Self::handle_call,               // 5
                Self::handle_pow,                // 6
                Self::handle_load_global,        // 7
                Self::handle_store_global,       // 8
                Self::handle_gt,                 // 9
                Self::handle_jump_if_false,      // 10
                Self::handle_jump,               // 11
                Self::handle_and,                // 12
                Self::handle_add_const,          // 13
                Self::handle_sub_const,          // 14
                Self::handle_or,                 // 15
                Self::handle_lt,                 // 16
                Self::handle_le,                 // 17
                Self::handle_ge,                 // 18
                Self::handle_eq,                 // 19
                Self::handle_neg,                // 20
                Self::handle_not,                // 21
                Self::handle_neq,                // 22
                Self::handle_le_const,           // 23
                Self::handle_push_str,           // 24
                Self::handle_def_fn,             // 25
                Self::handle_ret,                // 26
                Self::handle_fn_end,             // 27
                Self::handle_new_array,          // 28
                Self::handle_new_range,          // 29
                Self::handle_load_index,         // 30
                Self::handle_store_index,        // 31
                Self::handle_repeat,             // 32
                Self::handle_new_tuple,          // 33
                Self::handle_retl,               // 34
                Self::handle_store_global_dup,   // 35
                Self::handle_neq_const,          // 36]
                Self::handle_eof,                // 37
                Self::handle_eq_const          // 38
            ],
        }
    }

    fn parse_instruction_line(&mut self, source: &str) {
        for line in source.lines() {
            let parts = line.split_whitespace().collect::<Vec<&str>>();
            match parts[0] {
                "ADD" => self.instructions.push(Instruction::new(InstructionKind::Add, 0)),
                "SUB" => self.instructions.push(Instruction::new(InstructionKind::Sub, 1)),
                "MUL" => self.instructions.push(Instruction::new(InstructionKind::Mul, 2)),
                "PUSH" => {
                    let value = parts[1].parse::<i64>().unwrap();
                    self.instructions.push(Instruction::new(InstructionKind::Push { value }, 3));
                }
                "POP" => self.instructions.push(Instruction::new(InstructionKind::Pop, 4)),
                "CALL" => {
                    self.instructions.push(Instruction::new(InstructionKind::Call { index: parts[1].parse::<usize>().unwrap() }, 5));
                }
                "POW" => self.instructions.push(Instruction::new(InstructionKind::Pow, 6)),
                "LOAD_GLOBAL" => {
                    self.instructions.push(Instruction::new(InstructionKind::LoadGlobal { index: parts[1].parse::<usize>().unwrap() }, 7));
                }
                "STORE_GLOBAL" => {
                    self.instructions.push(Instruction::new(InstructionKind::StoreGlobal { index: parts[1].parse::<usize>().unwrap() }, 8));
                }
                "GT" => self.instructions.push(Instruction::new(InstructionKind::Gt, 9)),
                "JUMP_IF_FALSE" => {
                    let value = parts[1].parse::<usize>().unwrap();
                    self.instructions.push(Instruction::new(InstructionKind::JumpIfFalse { index: value - 1 }, 10));
                }
                "JUMP" => {
                    let value = parts[1].parse::<usize>().unwrap();
                    self.instructions.push(Instruction::new(InstructionKind::Jump { index: value - 1 }, 11));
                }
                "AND" => self.instructions.push(Instruction::new(InstructionKind::And, 12)),
                "ADD_CONST" => {
                    let value = parts[1].parse::<i64>().unwrap();
                    self.instructions.push(Instruction::new(InstructionKind::AddConst { value }, 13));
                }
                "SUB_CONST" => {
                    let value = parts[1].parse::<i64>().unwrap();
                    self.instructions.push(Instruction::new(InstructionKind::SubConst { value }, 14));
                }
                "OR" => self.instructions.push(Instruction::new(InstructionKind::Or, 15)),
                "LT" => self.instructions.push(Instruction::new(InstructionKind::Lt, 16)),
                "LE" => self.instructions.push(Instruction::new(InstructionKind::Le, 17)),
                "GE" => self.instructions.push(Instruction::new(InstructionKind::Ge, 18)),
                "EQ" => self.instructions.push(Instruction::new(InstructionKind::Eq, 19)),
                "NEG" => self.instructions.push(Instruction::new(InstructionKind::Neg, 20)),
                "NOT" => self.instructions.push(Instruction::new(InstructionKind::Not, 21)),
                "NEQ" => self.instructions.push(Instruction::new(InstructionKind::Neq, 22)),
                "LE_CONST" => {
                    let value = parts[1].parse::<i64>().unwrap();
                    self.instructions.push(Instruction::new(InstructionKind::LeConst { value }, 23));
                }
                "PUSH_STR" => {
                    let value = &parts[1..].join(" ");
                    let value = value.trim_matches('"').to_string();
                    self.instructions.push(Instruction::new(InstructionKind::PushStr { value }, 24));
                }
                "DEFINE_FUNC" => {
                    self.instructions.push(Instruction::new(InstructionKind::DefFn { index: parts[1].parse::<usize>().unwrap() }, 25));
                }
                "RET" => self.instructions.push(Instruction::new(InstructionKind::Ret, 26)),
                "END_FUNC" => self.instructions.push(Instruction::new(InstructionKind::FnEnd, 27)),
                "NewArray" => {
                    let value = parts[1].parse::<i64>().unwrap();
                    self.instructions.push(Instruction::new(InstructionKind::NewArray { size: value }, 28));
                }
                "NewRange" => {
                    self.instructions.push(Instruction::new(InstructionKind::NewRange, 29));
                }
                "LOAD_INDEX" => {
                    self.instructions.push(Instruction::new(InstructionKind::LoadIndex, 30));
                }
                "STORE_INDEX" => {
                    self.instructions.push(Instruction::new(InstructionKind::StoreIndex, 31));
                }
                "REPEAT" => {
                    self.instructions.push(Instruction::new(InstructionKind::Repeat, 32));
                }
                "NewTuple" => {
                    self.instructions.push(Instruction::new(InstructionKind::NewTuple, 33));
                }
                "RETL" => {
                    self.instructions.push(Instruction::new(InstructionKind::Retl { index: parts[1].parse::<usize>().unwrap() }, 34));
                }
                "STORE_GLOBAL_DUP" => {
                    self.instructions.push(Instruction::new(InstructionKind::StoreGlobalDup { index: parts[1].parse::<usize>().unwrap() }, 35));
                }
                "NEQ_CONST" => {
                    let value = parts[1].parse::<i64>().unwrap();
                    self.instructions.push(Instruction::new(InstructionKind::NeqConst { value }, 36));
                }
                "EQ_CONST" => {
                    let value = parts[1].parse::<i64>().unwrap();
                    self.instructions.push(Instruction::new(InstructionKind::EqConst { value }, 38));
                }
                _ => {
                    dbg!(line);
                    panic!("Invalid instruction");
                }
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

        self.instructions.push(Instruction::new(InstructionKind::Eof, 37));

        while self.index < self.instructions.len() {
            let instruction = &self.instructions[self.index];
            self.index += 1;
            let opcode = instruction.opcode();
            self.intructions_handlers[opcode](self);
        }
    }

    fn handle_add(&mut self) {
        let a = self.stack.pop().unwrap();
        let b = self.stack.pop().unwrap();
        self.stack.push(a + b);
    }

    fn handle_sub(&mut self) {
        let a = self.stack.pop().unwrap();
        let b = self.stack.pop().unwrap();
        self.stack.push(b - a);
    }

    fn handle_mul(&mut self) {
        let a = self.stack.pop().unwrap();
        let b = self.stack.pop().unwrap();
        self.stack.push(a * b);
    }

    fn handle_push(&mut self) {
        if let InstructionKind::Push { value } = &self.instructions[self.index - 1].kind {
            self.stack.push(Value::Integer(*value));
        }
    }

    fn handle_push_str(&mut self) {
        if let InstructionKind::PushStr { value } = &self.instructions[self.index - 1].kind {
            self.stack.push(Value::String(value.clone()));
        }
    }

    fn handle_pop(&mut self) {
        self.stack.pop();
    }

    fn handle_pow(&mut self) {
        let a = self.stack.pop().unwrap();
        let b = self.stack.pop().unwrap();
        self.stack.push(a.pow(&b));
    }

    fn handle_call(&mut self) {
        if let InstructionKind::Call { index } = &self.instructions[self.index - 1].kind {
            match index {
                0 => {
                    let string_format = self.stack.pop().unwrap();
                    let format_str = string_format.to_string(&self.memory);
                    let num_args = format_str.matches("{}").count();
                    let values: Vec<Value> = self.stack.drain(self.stack.len() - num_args..).collect();
                    let mut value_format = String::new();
                    let mut index = 0;

                    for c in format_str.chars() {
                        if c == '}' {
                            continue;
                        }

                        if c == '{' {
                            let value = values
                                .get(index)
                                .unwrap_or_else(|| panic!("Value not found"));
                            value_format.push_str(&value.to_string(&self.memory));
                            index += 1;
                        } else {
                            value_format.push(c);
                        }
                    }

                    print!("{}", value_format.replace("\\n", "\n"));
                }
                1 => {
                    if !self.stack.is_empty() {
                        let value = self.stack.pop().unwrap();
                        println!("{}", value.to_string(&self.memory));
                    }
                    let mut input = String::new();
                    std::io::stdin().read_line(&mut input).unwrap();
                    let value = input.trim().parse::<i64>().unwrap();
                    self.stack.push(Value::Integer(value));
                }
                2 => {
                    let value = self.stack.pop().unwrap();
                    if let Value::MemoryRef(key) = value {
                        let array = self.memory.get_value(&key);
                        match array {
                            ValInMemory::Array(array) => {
                                self.stack.push(Value::Integer(array.len() as i64));
                            }
                            _ => panic!("Invalid len"),
                        }
                    } else {
                        panic!("Invalid len")
                    }
                }
                _ => {
                    let fn_instructions = *unsafe { self.fn_table.get_unchecked(*index) };
                    self.pointer_frame += 1;
                    self.stack_call[self.pointer_call] = self.index ;
                    self.pointer_call += 1;
                    self.index = fn_instructions;
                }
            }
        }
    }

    fn handle_load_global(&mut self) {
        if let InstructionKind::LoadGlobal { index } = &self.instructions[self.index - 1].kind {
            let value = unsafe {
                self.stack_frame
                    .get_unchecked(self.pointer_frame)
                    .get_unchecked(*index)
            };
            self.stack.push(value.clone().unwrap());
        }
    }

    fn handle_store_global(&mut self) {
        if let InstructionKind::StoreGlobal { index } = &self.instructions[self.index - 1].kind {
            let value = self.stack.pop().expect("Value not found in stack");
            let frame = unsafe { self.stack_frame.get_unchecked_mut(self.pointer_frame) };
            frame[*index] = Some(value);
        }
    }

    fn handle_gt(&mut self) {
        let a = self.stack.pop().unwrap();
        let b = self.stack.pop().unwrap();
        self.stack.push(if b > a {
            Value::Integer(1)
        } else {
            Value::Integer(0)
        });
    }

    fn handle_lt(&mut self) {
        let a = self.stack.pop().unwrap();
        let b = self.stack.pop().unwrap();
        self.stack.push(if b < a {
            Value::Integer(1)
        } else {
            Value::Integer(0)
        });
    }

    fn handle_le(&mut self) {
        let a = self.stack.pop().unwrap();
        let b = self.stack.pop().unwrap();
        self.stack.push(if b <= a {
            Value::Integer(1)
        } else {
            Value::Integer(0)
        });
    }

    fn handle_ge(&mut self) {
        let a = self.stack.pop().unwrap();
        let b = self.stack.pop().unwrap();
        self.stack.push(if b >= a {
            Value::Integer(1)
        } else {
            Value::Integer(0)
        });
    }

    fn handle_eq(&mut self) {
        let a = self.stack.pop().unwrap();
        let b = self.stack.pop().unwrap();
        self.stack.push(if b == a {
            Value::Integer(1)
        } else {
            Value::Integer(0)
        });
    }

    fn handle_neq(&mut self) {
        let a = self.stack.pop().unwrap();
        let b = self.stack.pop().unwrap();
        self.stack.push(if b != a {
            Value::Integer(1)
        } else {
            Value::Integer(0)
        });
    }

    fn handle_jump_if_false(&mut self) {
        if let InstructionKind::JumpIfFalse { index } = &self.instructions[self.index - 1].kind {
            let value = self.stack.pop().unwrap();
            if value == Value::Integer(0) {
                self.index = *index;
            }
        }
    }

    fn handle_jump(&mut self) {
        if let InstructionKind::Jump { index } = &self.instructions[self.index - 1].kind {
            self.index = *index;
        }
    }

    fn handle_and(&mut self) {
        let a = self.stack.pop().unwrap();
        let b = self.stack.pop().unwrap();
        self.stack.push(if a != Value::Integer(0) && b != Value::Integer(0) {
            Value::Integer(1)
        } else {
            Value::Integer(0)
        });
    }

    fn handle_or(&mut self) {
        let a = self.stack.pop().unwrap();
        let b = self.stack.pop().unwrap();
        self.stack.push(if a != Value::Integer(0) || b != Value::Integer(0) {
            Value::Integer(1)
        } else {
            Value::Integer(0)
        });
    }

    fn handle_neg(&mut self) {
        let a = self.stack.pop().unwrap();
        self.stack.push(-a);
    }

    fn handle_not(&mut self) {
        let a = self.stack.pop().unwrap();
        self.stack.push(if a == Value::Integer(0) {
            Value::Integer(1)
        } else {
            Value::Integer(0)
        });
    }

    fn handle_def_fn(&mut self) {
        if let InstructionKind::DefFn { index } = &self.instructions[self.index - 1].kind {
            let fn_instructions = self.index;
            while !matches!(self.instructions[self.index].kind, InstructionKind::FnEnd) { 
                self.index += 1;
             }
             self.index += 1;
            self.fn_table[*index] = fn_instructions;
        }
    }

    fn handle_ret(&mut self) {
        if self.pointer_call > 0 {
            self.pointer_call -= 1;
            self.index = self.stack_call[self.pointer_call];
            self.pointer_frame -= 1;
        }
    }

    fn handle_retl(&mut self) {
        if let InstructionKind::Retl { index } = &self.instructions[self.index - 1].kind {
            let value = unsafe {
                self.stack_frame.get_unchecked(self.pointer_frame).get_unchecked(*index).clone()
            };
            self.stack.push(value.unwrap());
            if self.pointer_call > 0 {
                self.pointer_call -= 1;
                self.index = self.stack_call[self.pointer_call];
                self.pointer_frame -= 1;
            }
        }
    }

    fn handle_fn_end(&mut self) {
        self.pointer_call -= 1;
        self.index = self.stack_call[self.pointer_call];
        self.pointer_frame -= 1;
    }

    fn handle_add_const(&mut self) {
        if let InstructionKind::AddConst { value } = &self.instructions[self.index - 1].kind {
            let a = self.stack.pop().unwrap();
            self.stack.push(a + *value);
        }
    }

    fn handle_sub_const(&mut self) {
        if let InstructionKind::SubConst { value } = &self.instructions[self.index - 1].kind {
            let a = self.stack.pop().unwrap();
            self.stack.push(a - *value);
        }
    }

    fn handle_le_const(&mut self) {
        if let InstructionKind::LeConst { value } = &self.instructions[self.index - 1].kind {
            let a = self.stack.pop().unwrap();
            self.stack.push(if a <= Value::Integer(*value) {
                Value::Integer(1)
            } else {
                Value::Integer(0)
            });
        }
    }

    fn handle_new_array(&mut self) {
        if let InstructionKind::NewArray { size } = &self.instructions[self.index - 1].kind {
            let mut values = Vec::with_capacity(*size as usize);
            for _ in 0..*size {
                values.push(self.stack.pop().unwrap());
            }
            self.stack.push(self.memory.insert(ValInMemory::Array(values)));
        }
    }

    fn handle_new_range(&mut self) {
        let end = self.stack.pop().unwrap();
        let start = self.stack.pop().unwrap();
        match (start, end) {
            (Value::Integer(start), Value::Integer(end)) => {
                self.stack.push(Value::Range(start, end));
            }
            _ => panic!("Invalid range"),
        }
    }

    fn handle_load_index(&mut self) {
        let index = self.stack.pop().unwrap();
        let array_ref = self.stack.pop().unwrap();
        let index = match index {
            Value::Integer(index) => index,
            _ => panic!("Invalid index"),
        };
        match array_ref {
            Value::MemoryRef(key) => {
                let array = self.memory.get_value(&key);
                match array {
                    ValInMemory::Array(array) => {
                        self.stack.push(array[index as usize].clone());
                    }
                    ValInMemory::Tuple(array) => {
                        match array.get(&index) {
                            Some(value) => self.stack.push(value.clone()),
                            None => panic!("Index not found"),
                        }
                    }
                }
            }
            _ => panic!("Invalid index"),
        }
    }

    fn handle_store_index(&mut self) {
        let index = self.stack.pop().unwrap();
        let array_ref = self.stack.pop().unwrap();
        let value = self.stack.pop().unwrap();
        let index = match index {
            Value::Integer(index) => index,
            _ => panic!("Invalid index"),
        };
        match array_ref {
            Value::MemoryRef(key) => {
                let array = self.memory.get_value_mut(&key);
                match array {
                    ValInMemory::Array(array) => {
                        array[index as usize] = value;
                    }
                    ValInMemory::Tuple(array) => {
                        array.insert(index, value);
                    }
                }
            }
            _ => panic!("Invalid index"),
        }
    }

    fn handle_new_tuple(&mut self) {
        let mut values = HashMap::new();
        while let Some(value) = self.stack.pop() {
            let key = self.stack.pop().unwrap();
            let key = match key {
                Value::Integer(key) => key,
                _ => panic!("Invalid key"),
            };
            values.insert(key, value);
        }
        self.stack.push(self.memory.insert(ValInMemory::Tuple(values)));
    }

    fn handle_repeat(&mut self) {
        let times = self.stack.pop().unwrap();
        let value = self.stack.pop().unwrap();
        match (value, times) {
            (Value::Integer(value), Value::Integer(times)) => {
                let mut values = Vec::with_capacity(times as usize);
                for _ in 0..times {
                    values.push(Value::Integer(value));
                }
                self.stack.push(self.memory.insert(ValInMemory::Array(values)));
            }
            (Value::String(value), Value::Integer(times)) => {
                let mut values = Vec::with_capacity(times as usize);
                for _ in 0..times {
                    values.push(Value::String(value.clone()));
                }
                self.stack.push(self.memory.insert(ValInMemory::Array(values)));
            }
            (Value::MemoryRef(key), Value::Integer(times)) => {
                let memory_value = self.memory.get_value(&key).clone();
                match memory_value {
                    ValInMemory::Array(array) => {
                        let mut values = Vec::with_capacity(times as usize * array.len());
                        for _ in 0..times {
                            let ref_memo = self.memory.insert(ValInMemory::Array(array.clone()));
                            values.push(ref_memo);
                        }
                        self.stack.push(self.memory.insert(ValInMemory::Array(values)));
                    }
                    ValInMemory::Tuple(tuple) => {
                        let mut values = Vec::with_capacity(times as usize * tuple.len());
                        for _ in 0..times {
                            values.push(self.memory.insert(ValInMemory::Tuple(tuple.clone())));
                        }
                        self.stack.push(self.memory.insert(ValInMemory::Array(values)));
                    }
                }
            }
            _ => panic!("Invalid repeat"),
        }
    }

    fn handle_store_global_dup(&mut self) {
        if let InstructionKind::StoreGlobalDup { index } = &self.instructions[self.index - 1].kind {
            let value = self.stack.pop().expect("Value not found in stack");
            self.stack.push(value.clone());
            let frame = unsafe {
                self.stack_frame
                .get_unchecked_mut(self.pointer_frame)
            }; 
            frame[*index] = Some(value);
        }
    }

    fn handle_neq_const(&mut self) {
        if let InstructionKind::NeqConst { value } = &self.instructions[self.index - 1].kind {
            let a = self.stack.pop().unwrap();
            self.stack.push(if a != Value::Integer(*value) {
                Value::Integer(1)
            } else {
                Value::Integer(0)
            });
        }
    }

    fn handle_eq_const(&mut self) {
        if let InstructionKind::EqConst { value } = &self.instructions[self.index - 1].kind {
            let a = self.stack.pop().unwrap();
            self.stack.push(if a == Value::Integer(*value) {
                Value::Integer(1)
            } else {
                Value::Integer(0)
            });
        }
    }

    fn handle_eof(&mut self) {
        exit(0);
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
