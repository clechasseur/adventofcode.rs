use crate::forth;
use crate::forth::stack::Stack;
use crate::forth::word::Words;

pub fn dup(stack: &mut Stack, _dictionary: &Words) -> forth::Result<()> {
    stack.push(stack.peek()?);
    Ok(())
}

pub fn drop(stack: &mut Stack, _dictionary: &Words) -> forth::Result<()> {
    stack.pop().map(|_| ())
}

pub fn swap(stack: &mut Stack, _dictionary: &Words) -> forth::Result<()> {
    let b = stack.pop()?;
    let a = stack.pop()?;
    stack.push(b);
    stack.push(a);
    Ok(())
}

pub fn over(stack: &mut Stack, _dictionary: &Words) -> forth::Result<()> {
    let top = stack.pop()?;
    let prev = stack.peek()?;
    stack.push(top);
    stack.push(prev);
    Ok(())
}
