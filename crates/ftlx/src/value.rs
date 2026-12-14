use std::fmt;

use crate::number::Number;

/// A value that can be either a string or a number.
///
/// Used as the parameter type for generated localization methods.
/// Callers can pass any type that implements `Into<Value>`:
/// strings (`&str`, `String`), integers (`i8`..`i128`, `isize`, `u8`..`u128`, `usize`),
/// floats (`f32`, `f64`), or a `Value` directly.
#[derive(Clone)]
pub enum Value {
    Number(Number),
    String(String),
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Number(n) => write!(f, "{n}"),
            Value::String(s) => write!(f, "{s}"),
        }
    }
}

impl From<&str> for Value {
    fn from(s: &str) -> Self {
        Value::String(s.to_string())
    }
}

impl From<String> for Value {
    fn from(s: String) -> Self {
        Value::String(s)
    }
}

macro_rules! impl_from_number_value {
    ($($ty:ty),* $(,)?) => {
        $(
            impl From<$ty> for Value {
                fn from(n: $ty) -> Self {
                    Value::Number(Number::from(n))
                }
            }
        )*
    };
}

impl_from_number_value!(
    f64, f32, i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize,
);
