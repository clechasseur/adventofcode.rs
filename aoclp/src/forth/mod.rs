//! Implementation of an interpreter for a simple subset of [Forth].
//!
//! This has been copied from [my solution] to an [exercise] on the [Exercism] [Rust track].
//!
//! For more information, see [`Forth`].
//!
//! [Forth]: https://en.wikipedia.org/wiki/Forth_(programming_language)
//! [my solution]: https://exercism.org/tracks/rust/exercises/forth/solutions/clechasseur
//! [exercise]: https://exercism.org/tracks/rust/exercises/forth
//! [Exercism]: https://exercism.org/
//! [Rust track]: https://exercism.org/tracks/rust

pub mod stack;
pub mod word;

use crate::forth::stack::Stack;
use crate::forth::word::builtins::add_builtin_words;
use crate::forth::word::custom::CustomWord;
use crate::forth::word::value::ValueWord;
use crate::forth::word::{WordRc, Words, wrap_fn_word};

/// Values that can be pushed to a Forth [`Stack`] (`i64`s).
pub type Value = i64;

/// [`Result`](std::result::Result) type used by this crate. Uses our [`Error`] type by default.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// A minimalistic Forth interpreter.
///
/// To use, first call [`eval`] to evaluate a series of "words". This will parse the sequence and
/// execute the corresponding operations, possibly manipulating the [`stack`]. Any definition of
/// new (or even existing) words will be saved in the interpreter for later.
///
/// It is possible to call [`eval`] multiple times; state is persisted between calls.
///
/// Then, the final result of the computation(s) can be checked by examining the interpreter's
/// [`stack`].
///
/// ## Example
///
/// ```
/// # use aoclp::forth::Forth;
/// #
/// let mut forth = Forth::new();
/// assert!(forth.eval("1 2 + 3 * DUP 4 SWAP").is_ok());
/// assert!(
///     forth
///         .eval(": deflabox OVER DUP ; deflabox 23 deflabox")
///         .is_ok()
/// );
/// assert_eq!(&[9, 4, 9, 4, 4, 23, 4, 4], forth.stack());
/// ```
///
/// [`eval`]: Forth::eval
/// [`stack`]: Forth::stack
pub struct Forth {
    stack: Stack,
    words: Words,
}

/// Types of errors that can occur when [`eval`]uating [`Forth`] sequences.
///
/// [`eval`]: Forth::eval
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum Error {
    /// An attempt was made to divide a number by zero.
    ///
    /// ## Example
    ///
    /// ```
    /// # use aoclp::forth;
    /// # use aoclp::forth::Forth;
    /// #
    /// let mut forth = Forth::new();
    /// assert_eq!(Err(forth::Error::DivisionByZero), forth.eval("42 0 /"));
    /// ```
    DivisionByZero,

    /// An operation required a certain number of values to be on the stack, but the stack didn't
    /// have enough values.
    ///
    /// ## Example
    ///
    /// ```
    /// # use aoclp::forth;
    /// # use aoclp::forth::Forth;
    /// #
    /// let mut forth = Forth::new();
    /// assert_eq!(Err(forth::Error::StackUnderflow), forth.eval("1 DROP DROP"));
    /// ```
    StackUnderflow,

    /// An unknown word was specified.
    ///
    /// ## Example
    ///
    /// ```
    /// # use aoclp::forth;
    /// # use aoclp::forth::Forth;
    /// #
    /// let mut forth = Forth::new();
    /// assert_eq!(
    ///     Err(forth::Error::UnknownWord),
    ///     forth.eval("Cahf ah nafl mglw'nafh hh' ahor syha'h ah'legeth, ng llll or'azath syha'hnahh n'ghftephai n'gha ahornah ah'mglw'nafh"),
    /// );
    /// ```
    UnknownWord,

    /// The name specified for a custom word was invalid (e.g., it was a number).
    ///
    /// OR
    ///
    /// A custom word definition was not terminated properly.
    ///
    /// ## Example
    ///
    /// ```
    /// # use aoclp::forth;
    /// # use aoclp::forth::Forth;
    /// #
    /// let mut forth = Forth::new();
    /// assert_eq!(Err(forth::Error::InvalidWord), forth.eval(": 1 2 ;"));
    /// assert_eq!(Err(forth::Error::InvalidWord), forth.eval(": unfinished"));
    /// ```
    InvalidWord,
}

impl Forth {
    /// Creates a new [`Forth`] interpreter with an empty [`stack`] and no known custom words.
    ///
    /// ## Built-in words
    ///
    /// The interpreter will know all built-in words by default:
    ///
    /// | Built-in word | Effect                                                                   |
    /// |---------------|--------------------------------------------------------------------------|
    /// | `+`           | Add the top two values on the stack, push result                         |
    /// | `-`           | Subtract the top stack value from the second-to-top one, push result     |
    /// | `*`           | Multiply the top two values on the stack, push result                    |
    /// | `/`           | Divide the second-to-top value on the stack by the top one, push result  |
    /// | `DUP`         | Duplicate the top stack value                                            |
    /// | `DROP`        | Drop the top stack value, discarding it                                  |
    /// | `SWAP`        | Swap the first two values on the stack                                   |
    /// | `OVER`        | Read the second-to-last stack value (without removing it), push it again |
    ///
    /// [`stack`]: Self::stack
    pub fn new() -> Self {
        let mut words = Words::new();
        add_builtin_words(&mut words);

        Self { stack: Stack::new(), words }
    }

    /// Returns a reference to the current values on the interpreter's stack.
    pub fn stack(&self) -> &[Value] {
        &self.stack
    }

    /// Clears the interpreter's [`stack`].
    ///
    /// [`stack`]: Self::stack
    pub fn clear_stack(&mut self) {
        self.stack.clear();
    }

    /// Adds a word to the interpreter's dictionary. The given function will be called when
    /// the word is processed by the interpreter.
    ///
    /// If the word was already defined, its existing definition will be overwritten.
    ///
    /// ## Example
    ///
    /// ```
    /// # use aoclp::forth;
    /// # use aoclp::forth::Forth;
    /// # use aoclp::forth::stack::Stack;
    /// # use aoclp::forth::word::Words;
    /// #
    /// fn increment(stack: &mut Stack, _dictionary: &Words) -> forth::Result<()> {
    ///     let a = stack.pop()?;
    ///     stack.push(a + 1);
    ///     Ok(())
    /// }
    ///
    /// let mut forth = Forth::new();
    /// forth.define_word("++", increment);
    /// assert!(forth.eval("66 ++").is_ok());
    /// assert_eq!(&[67], forth.stack());
    /// ```
    pub fn define_word<S, F>(&mut self, word: S, op: F)
    where
        S: Into<String>,
        F: Fn(&mut Stack, &Words) -> Result<()> + 'static,
    {
        self.words.insert(word.into(), wrap_fn_word(op));
    }

    /// Evaluates an input sequence and executes its operations.
    ///
    /// After execution, it is possible to access the values on the [`stack`] to see the final
    /// result(s).
    ///
    /// This method can be called multiple times. The stack and any defined custom words will
    /// persist between calls.
    ///
    /// ## Defining words
    ///
    /// Words can be defined using the following syntax:
    ///
    /// ```forth
    /// : name instructions... ;
    /// ```
    ///
    /// This creates a word called `name` that, when executed, will result in the execution of its
    /// corresponding instructions. Note that _defining_ the word does not execute it per se; it
    /// needs to be passed later in the sequence. Example:
    ///
    /// ```forth
    /// : foo 2 dup ; foo
    /// ```
    ///
    /// will result in the following stack:
    ///
    /// ```forth
    /// 2 2
    /// ```
    ///
    /// Corresponding Rust example:
    ///
    /// ```
    /// # use aoclp::forth::Forth;
    /// #
    /// let mut forth = Forth::new();
    /// assert!(forth.eval(": foo 2 dup ; foo").is_ok());
    /// assert_eq!(&[2, 2], forth.stack());
    /// ```
    ///
    /// ## Redefinitions
    ///
    /// It is possible to define a certain word multiple times. When a word is redefined, any
    /// reference to the word _after that point_ in the sequence will use the new definition, but
    /// references to the word _before that point_ will still refer to the previous definition.
    /// Example:
    ///
    /// ```forth
    /// : foo 1 ; : bar foo ; : foo 2 ; foo bar
    /// ```
    ///
    /// Here, `foo` is defined twice, but the reference to `foo` inside the definition of `bar`
    /// refers to the _first_ definition of `foo`. Thus, the execution of `foo bar` will leave the
    /// stack with
    ///
    /// ```forth
    /// 2 1
    /// ```
    ///
    /// Corresponding Rust example:
    ///
    /// ```
    /// # use aoclp::forth::Forth;
    /// #
    /// let mut forth = Forth::new();
    /// assert!(
    ///     forth
    ///         .eval(": foo 1 ; : bar foo ; : foo 2 ; foo bar")
    ///         .is_ok()
    /// );
    /// assert_eq!(&[2, 1], forth.stack());
    /// ```
    ///
    /// ## Overriding built-in words
    ///
    /// It is possible to redefine a built-in word, even an arithmetic operator. For example:
    ///
    /// ```forth
    /// 1 2 + : + - ; 3 4 +
    /// ```
    ///
    /// will result in the following stack:
    ///
    /// ```forth
    /// 3 -1
    /// ```
    ///
    /// Corresponding Rust example:
    ///
    /// ```
    /// # use aoclp::forth::Forth;
    /// #
    /// let mut forth = Forth::new();
    /// assert!(forth.eval("1 2 + : + - ; 3 4 +").is_ok());
    /// assert_eq!(&[3, -1], forth.stack());
    /// ```
    ///
    /// ## Definitions within definitions
    ///
    /// It is possible to define a word within the definition to another word; however, all words
    /// are stored in the dictionary at the same level (e.g. the inner definition will not be
    /// scoped to the outer definition only). Example:
    ///
    /// ```forth
    /// : foo : bar 2 ; bar bar ; foo bar
    /// ```
    ///
    /// will result in the following stack:
    ///
    /// ```forth
    /// 2 2 2
    /// ```
    ///
    /// Corresponding Rust example:
    ///
    /// ```
    /// # use aoclp::forth::Forth;
    /// #
    /// let mut forth = Forth::new();
    /// assert!(forth.eval(": foo : bar 2 ; bar bar ; foo bar").is_ok());
    /// assert_eq!(&[2, 2, 2], forth.stack());
    /// ```
    ///
    /// Note however that words are added to the diction when their definition's terminal `;` token
    /// is encountered. Thus, an inner definition will be added to the dictionary _before_ its
    /// outer definition. This can be used to implement seemingly-recursive words:
    ///
    /// ```forth
    /// : foo : foo 2 ; foo ; foo foo
    /// ```
    ///
    /// It seems like this shouldn't work, but when `foo` is encountered in the outer `foo`
    /// definition, it will refer to its inner definition, while the `foo`s outside both
    /// definitions will refer to the outer definition. This will result in the following stack:
    ///
    /// ```forth
    /// 2 2
    /// ```
    ///
    /// Corresponding Rust example:
    ///
    /// ```
    /// # use aoclp::forth::Forth;
    /// #
    /// let mut forth = Forth::new();
    /// assert!(forth.eval(": foo : foo 2 ; foo ; foo foo").is_ok());
    /// assert_eq!(&[2, 2], forth.stack());
    /// ```
    ///
    /// ## Eager validation
    ///
    /// Existence of words referred to in the sequence is validated when the word is encountered.
    /// Thus, an unknown word will result in an [`Error::UnknownWord`], but the rest of the
    /// sequence will not be executed. For example:
    ///
    /// ```
    /// # use aoclp::forth;
    /// # use aoclp::forth::Forth;
    /// #
    /// let mut forth = Forth::new();
    /// assert_eq!(Err(forth::Error::UnknownWord), forth.eval("foo 1 2"));
    /// assert!(forth.stack().is_empty());
    /// ```
    ///
    /// ##  Case insensitivity
    ///
    /// Words are evaluated in a case-insensitive manner. For example:
    ///
    /// ```
    /// # use aoclp::forth::Forth;
    /// #
    /// let mut forth = Forth::new();
    /// assert!(forth.eval("1 DUP dup DuP dUp").is_ok());
    /// assert_eq!(&[1, 1, 1, 1, 1], forth.stack());
    /// ```
    ///
    /// ## Errors
    ///
    /// See [`Error`] for details on possible error conditions.
    ///
    /// [`stack`]: Self::stack
    pub fn eval<S>(&mut self, input: S) -> Result<()>
    where
        S: AsRef<str>,
    {
        let mut tokens = input.as_ref().split_whitespace();
        self.parse(&mut tokens, true)
            .and_then(|word| word.call(&mut self.stack, &self.words))
    }

    fn parse<'a, I>(&mut self, tokens: &mut I, topmost: bool) -> Result<WordRc>
    where
        I: Iterator<Item = &'a str>,
    {
        let mut inner_words = Vec::new();

        loop {
            // This loop parses the sequence token by token.
            match tokens.next() {
                // A `:` starts a new custom word definition.
                Some(":") => self.parse_custom_word(tokens)?,

                // A terminal `;` is an error if encountered in the topmost parsing,
                // since it means it is not matched by a corresponding `:`.
                Some(";") if topmost => return Err(Error::InvalidWord),

                // A terminal `;` when parsing a definition ends the definition. Any
                // remaining tokens will be used to continue parsing sequence afterwards.
                Some(";") => break,

                // Any token except those above should be interpreted as a "simple word".
                Some(token) => inner_words.push(self.parse_simple_word(token)?),

                // Reaching the end of the sequence is normal in the topmost parsing,
                // but an error when parsing a definition (since it means it is unterminated).
                None if topmost => break,
                None => return Err(Error::InvalidWord),
            }
        }

        Ok(CustomWord::wrap(inner_words))
    }

    fn parse_simple_word(&self, token: &str) -> Result<WordRc> {
        token
            .parse()
            .map(ValueWord::wrap)
            .or_else(|_| self.words.get(&token.to_uppercase()))
    }

    fn parse_custom_word<'a, I>(&mut self, tokens: &mut I) -> Result<()>
    where
        I: Iterator<Item = &'a str>,
    {
        let word = tokens.next().ok_or(Error::InvalidWord).and_then(|word| {
            match word.parse::<Value>() {
                Ok(_) => Err(Error::InvalidWord),
                Err(_) => Ok(word.to_uppercase()),
            }
        })?;
        let op = self.parse(tokens, false)?;
        self.words.insert(word, op);
        Ok(())
    }
}

impl Default for Forth {
    /// Creates a new, empty [`Forth`] interpreter.
    ///
    /// This is the same as calling [`Forth::new`].
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn test_default() {
        let forth = Forth::default();
        assert!(forth.stack().is_empty());
    }
}
