fn main() {
    println!("start");
}
#[derive(Debug)]
enum CustomError<'a> {
    EvalError(&'a str),
    TokenizeError(&'a str),
}

#[derive(Debug, PartialEq, Clone, Copy)]
enum Object<'a> {
    Int(i64),
    Bool(bool),
    BuiltinFn(&'a str),
}

impl<'a> Object<'a> {
    fn get_int(&self) -> Result<i64, CustomError<'a>> {
        match self {
            Self::Int(i) => Ok(*i),
            _ => Err(CustomError::EvalError("expected int")),
        }
    }
    fn get_bool(&self) -> Result<bool, CustomError<'a>> {
        match self {
            Self::Bool(i) => Ok(*i),
            _ => Err(CustomError::EvalError("expected bool")),
        }
    }
}

#[derive(Debug, PartialEq)]
enum MetaObject<'a> {
    Atom(Object<'a>),
    Symbol(&'a str),
    List(Vec<MetaObject<'a>>),
}

fn reader<'a>(stream: &'a str) -> Result<(&'a str, MetaObject<'a>), CustomError<'a>> {
    match stream.chars().next() {
        Some('(') => {
            let (rest, obj) = reader_list(&stream[1..], Vec::new())?;
            Ok((rest, MetaObject::List(obj)))
        }
        Some(c) if c.is_ascii_whitespace() => reader(&stream[1..]),
        Some(c) if c.is_ascii_digit() => {
            let (rest, obj) = read_digit(stream, 0)?;
            Ok((rest, MetaObject::Atom(Object::Int(obj))))
        }
        Some(c) if c.is_ascii_alphabetic() | can_be_symbol(c) => {
            let (rest, obj) = read_symbol(stream, 1);
            Ok((rest, MetaObject::Symbol(obj)))
        }
        _ => Err(CustomError::TokenizeError("unexpected letter")),
    }
}

fn read_digit<'a>(stream: &'a str, int: i64) -> Result<(&'a str, i64), CustomError<'a>> {
    match stream.chars().next() {
        Some(c) if c.is_ascii_digit() => {
            read_digit(&stream[1..], int * 10 + c.to_digit(10).unwrap() as i64)
        }
        Some(c) if c.is_ascii_alphabetic() => Err(CustomError::TokenizeError("unexpected letter")),
        _ => Ok((&stream[0..], int)),
    }
}
fn can_be_symbol(c: char) -> bool {
    matches!(c, '+' | '*' | '-' | '<' | '_')
}

fn read_symbol<'a>(stream: &'a str, i: usize) -> (&'a str, &'a str) {
    match stream.chars().nth(i) {
        Some(c) if c.is_ascii_alphanumeric() | can_be_symbol(c) => read_symbol(stream, i + 1),
        _ => (&stream[i..], &stream[..i]),
    }
}
fn reader_list<'a>(
    stream: &'a str,
    mut list: Vec<MetaObject<'a>>,
) -> Result<(&'a str, Vec<MetaObject<'a>>), CustomError<'a>> {
    match stream.chars().next() {
        Some(')') => Ok((&stream[1..], list)),
        _ => {
            let (rest, obj) = reader(stream)?;
            list.push(obj);
            reader_list(rest, list)
        }
    }
}

fn eval<'a>(ast: &MetaObject<'a>) -> Result<Object<'a>, CustomError<'a>> {
    match ast {
        MetaObject::Atom(atom) => Ok(*atom),
        MetaObject::Symbol("true") => Ok(Object::Bool(true)),
        MetaObject::Symbol("false") => Ok(Object::Bool(false)),
        MetaObject::Symbol("if") => Ok(Object::BuiltinFn("if")),
        MetaObject::Symbol("+") => Ok(Object::BuiltinFn("+")),
        MetaObject::Symbol("-") => Ok(Object::BuiltinFn("-")),
        MetaObject::Symbol("*") => Ok(Object::BuiltinFn("*")),
        MetaObject::Symbol("<") => Ok(Object::BuiltinFn("<")),
        MetaObject::List(list) => {
            if list.is_empty() {
                return Err(CustomError::EvalError("unexpected"));
            }
            let fun = eval(&list[0])?;
            let arg = &list[1..];
            apply(fun, arg)
        }
        _ => todo!(),
    }
}

fn apply<'a>(fun: Object<'a>, arg: &[MetaObject<'a>]) -> Result<Object<'a>, CustomError<'a>> {
    match fun {
        Object::BuiltinFn("if") => {
            if arg.len() != 3 {
                return Err(CustomError::EvalError("should be function here"));
            }
            let cond = eval(&arg[0])?;
            if cond.get_bool()? {
                eval(&arg[1])
            } else {
                eval(&arg[2])
            }
        }
        Object::BuiltinFn("+") => {
            if arg.len() < 2 {
                return Err(CustomError::EvalError("should be function here"));
            }
            let mut result = 0;
            for lhs in arg {
                result += eval(lhs)?.get_int()?;
            }
            Ok(Object::Int(result))
        }
        Object::BuiltinFn("-") => {
            if arg.len() < 2 {
                return Err(CustomError::EvalError("should be function here"));
            }
            let mut result = 0;
            for lhs in arg {
                result -= eval(lhs)?.get_int()?;
            }
            Ok(Object::Int(result))
        }
        Object::BuiltinFn("*") => {
            if arg.len() < 2 {
                return Err(CustomError::EvalError("should be function here"));
            }
            let mut result = 1;
            for lhs in arg {
                result *= eval(lhs)?.get_int()?;
            }
            Ok(Object::Int(result))
        }
        Object::BuiltinFn("<") => {
            if arg.len() != 2 {
                return Err(CustomError::EvalError("should be function here"));
            }
            let lhs = eval(&arg[0])?.get_int()?;
            let rhs = eval(&arg[1])?.get_int()?;
            Ok(Object::Bool(lhs < rhs))
        }
        _ => Err(CustomError::EvalError("should be function here")),
    }
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn reader_test() {
        let (_, result1) = reader("100").expect("fail to read 100");
        assert_eq!(result1, MetaObject::Atom(Object::Int(100)));
        let (_, result2) = reader("-test").expect("fail to read 100");
        assert_eq!(result2, MetaObject::Symbol("-test"));
        let (_, result3) = reader("()").expect("fail to read 100");
        assert_eq!(result3, MetaObject::List(Vec::new()));
        let (_, result4) = reader("(+ 100 200 test)").expect("fail to read 100");
        assert_eq!(
            result4,
            MetaObject::List(vec![
                MetaObject::Symbol("+"),
                MetaObject::Atom(Object::Int(100)),
                MetaObject::Atom(Object::Int(200)),
                MetaObject::Symbol("test"),
            ])
        );
    }
    #[test]
    fn eval_test() {
        let (_, result1) = reader("100").expect("fail to read 100");
        assert_eq!(eval(&result1).unwrap(), Object::Int(100));
        let (_, result2) = reader("(+ 1 2 3)").expect("fail to read 100");
        assert_eq!(eval(&result2).unwrap(), Object::Int(6));
        let (_, result3) = reader("(< 1 2)").expect("fail to read 100");
        assert_eq!(eval(&result3).unwrap(), Object::Bool(true));
        let (_, result4) =
            reader("(if (< 1 2) (+ 1 2 3 4) (* 1 2 3 4))").expect("fail to read 100");
        assert_eq!(eval(&result4).unwrap(), Object::Int(10));
        let (_, result5) =
            reader("(if (< 3 2) (+ 1 2 3 4) (* 1 2 3 4))").expect("fail to read 100");
        assert_eq!(eval(&result5).unwrap(), Object::Int(24));
    }
}
