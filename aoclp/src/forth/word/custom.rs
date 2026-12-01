use std::rc::Rc;

use crate::forth;
use crate::forth::stack::Stack;
use crate::forth::word::{Word, WordRc, Words};

pub struct CustomWord {
    inner_words: Vec<WordRc>,
}

impl CustomWord {
    pub fn wrap(inner_words: Vec<WordRc>) -> WordRc {
        Rc::new(Self { inner_words })
    }
}

impl Word for CustomWord {
    fn call(&self, stack: &mut Stack, dictionary: &Words) -> forth::Result<()> {
        self.inner_words
            .iter()
            .try_fold((), |_, word| word.call(stack, dictionary))
    }
}
