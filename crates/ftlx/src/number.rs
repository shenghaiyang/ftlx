use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Number {
    I8(i8),
    I16(i16),
    I32(i32),
    I64(i64),
    I128(i128),
    Isize(isize),
    U8(u8),
    U16(u16),
    U32(u32),
    U64(u64),
    U128(u128),
    Usize(usize),
    F32(f32),
    F64(f64),
}

impl fmt::Display for Number {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Number::I8(n) => write!(f, "{n}"),
            Number::I16(n) => write!(f, "{n}"),
            Number::I32(n) => write!(f, "{n}"),
            Number::I64(n) => write!(f, "{n}"),
            Number::I128(n) => write!(f, "{n}"),
            Number::Isize(n) => write!(f, "{n}"),
            Number::U8(n) => write!(f, "{n}"),
            Number::U16(n) => write!(f, "{n}"),
            Number::U32(n) => write!(f, "{n}"),
            Number::U64(n) => write!(f, "{n}"),
            Number::U128(n) => write!(f, "{n}"),
            Number::Usize(n) => write!(f, "{n}"),
            Number::F32(n) => write!(f, "{n}"),
            Number::F64(n) => write!(f, "{n}"),
        }
    }
}

impl Number {
    pub fn abs_string(&self) -> String {
        match *self {
            Number::I8(n) => n.unsigned_abs().to_string(),
            Number::I16(n) => n.unsigned_abs().to_string(),
            Number::I32(n) => n.unsigned_abs().to_string(),
            Number::I64(n) => n.unsigned_abs().to_string(),
            Number::I128(n) => n.unsigned_abs().to_string(),
            Number::Isize(n) => n.unsigned_abs().to_string(),
            Number::U8(n) => n.to_string(),
            Number::U16(n) => n.to_string(),
            Number::U32(n) => n.to_string(),
            Number::U64(n) => n.to_string(),
            Number::U128(n) => n.to_string(),
            Number::Usize(n) => n.to_string(),
            Number::F32(n) => n.abs().to_string(),
            Number::F64(n) => n.abs().to_string(),
        }
    }
}

macro_rules! impl_from_number {
    ($($variant:ident => $ty:ty),* $(,)?) => {
        $(
            impl From<$ty> for Number {
                fn from(n: $ty) -> Self {
                    Number::$variant(n)
                }
            }
        )*
    };
}

impl_from_number!(
    I8 => i8,
    I16 => i16,
    I32 => i32,
    I64 => i64,
    I128 => i128,
    Isize => isize,
    U8 => u8,
    U16 => u16,
    U32 => u32,
    U64 => u64,
    U128 => u128,
    Usize => usize,
    F32 => f32,
    F64 => f64,
);

#[cfg(test)]
mod tests {
    use crate::number::Number;

    #[test]
    fn number_from_integer_types() {
        assert_eq!(Number::from(1i8), Number::I8(1));
        assert_eq!(Number::from(1i16), Number::I16(1));
        assert_eq!(Number::from(1i32), Number::I32(1));
        assert_eq!(Number::from(1i64), Number::I64(1));
        assert_eq!(Number::from(1i128), Number::I128(1));
        assert_eq!(Number::from(1isize), Number::Isize(1));
        assert_eq!(Number::from(1u8), Number::U8(1));
        assert_eq!(Number::from(1u16), Number::U16(1));
        assert_eq!(Number::from(1u32), Number::U32(1));
        assert_eq!(Number::from(1u64), Number::U64(1));
        assert_eq!(Number::from(1u128), Number::U128(1));
        assert_eq!(Number::from(1usize), Number::Usize(1));
    }

    #[test]
    fn number_from_float_types() {
        assert_eq!(Number::from(1.5f32), Number::F32(1.5));
        assert_eq!(Number::from(1.5f64), Number::F64(1.5));
    }

    #[test]
    fn number_abs_string_preserves_integer_precision() {
        assert_eq!(Number::from(u64::MAX).abs_string(), "18446744073709551615");
        assert_eq!(Number::from(i64::MIN).abs_string(), "9223372036854775808");
        assert_eq!(Number::from(-1.5f64).abs_string(), "1.5");
    }
}
