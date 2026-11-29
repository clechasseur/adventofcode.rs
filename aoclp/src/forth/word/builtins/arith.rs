use crate::forth;
use crate::forth::stack::Stack;
use crate::forth::word::Words;

// A little helper macro to save on code duplication for simple arithmetic operators.
macro_rules! arith_op {
    (
        $(#[$attr:meta])*
        $vis:vis $nam:ident($arith_op:tt);
    ) => {
        $(#[$attr])*
        $vis fn $nam(stack: &mut $crate::forth::stack::Stack, _dictionary: &$crate::forth::word::Words) -> $crate::forth::Result<()> {
            let b = stack.pop()?;
            let a = stack.pop()?;
            stack.push(a $arith_op b);
            Ok(())
        }
    };
}

arith_op! {
    pub plus(+);
}
arith_op! {
    pub minus(-);
}
arith_op! {
    pub times(*);
}

pub fn quot(stack: &mut Stack, _dictionary: &Words) -> forth::Result<()> {
    let den = stack.pop()?;
    let num = stack.pop()?;
    match den {
        0 => Err(forth::Error::DivisionByZero),
        den => {
            stack.push(num / den);
            Ok(())
        },
    }
}
