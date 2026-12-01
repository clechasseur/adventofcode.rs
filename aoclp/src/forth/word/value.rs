use std::rc::Rc;

use crate::forth;
use crate::forth::Value;
use crate::forth::stack::Stack;
use crate::forth::word::{Word, WordRc, Words};

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct ValueWord(pub Value);

impl ValueWord {
    pub fn wrap(value: Value) -> WordRc {
        Rc::new(ValueWord(value))
    }
}

impl Word for ValueWord {
    fn call(&self, stack: &mut Stack, _dictionary: &Words) -> forth::Result<()> {
        stack.push(self.0);
        Ok(())
    }
}
