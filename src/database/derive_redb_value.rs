use std::{marker::PhantomData, mem::MaybeUninit};



/// Derives [`redb::Value`] for the given struct. 
/// Ensure the struct implements [`wincode::SchemaWrite`] and [`wincode::SchemaRead`].
#[macro_export]
macro_rules! derive_redb_dynamic_value {
    ($struct:ty) => {
        impl $struct {
            const FIXED_WIDTH: Option<usize> = {
                match <Self as wincode::SchemaWrite<wincode::config::DefaultConfig>>::TYPE_META {
                    wincode::TypeMeta::Dynamic => None,
                    wincode::TypeMeta::Static { .. } => derive_redb_dynamic_value!(@throw_fixed_err for $struct),
                }
            };
            
        }
        
        impl redb::Value for $struct {
            type SelfType<'a> = Self;
        
            type AsBytes<'a> = Vec<u8>;
        
            fn fixed_width() -> Option<usize> {
                Self::FIXED_WIDTH
            }
        
            fn from_bytes<'a>(data: &'a [u8]) -> Self::SelfType<'a>
            where
                Self: 'a,
            {
                wincode::deserialize(data).unwrap()
            }
        
            fn as_bytes<'a, 'b: 'a>(value: &'a Self::SelfType<'b>) -> Self::AsBytes<'a> {
                wincode::serialize(value).unwrap()
            }
        
            fn type_name() -> redb::TypeName {
                redb::TypeName::new(stringify!($struct))
            }
        }
    };
    (@throw_fixed_err for $struct:ty) => {
        panic!(concat!("struct is has a fixed length. Use derive_redb_static_value!(", stringify!($struct), ")"))
    };
}

/// Derives [`redb::Value`] for the given struct. 
/// Ensure the struct implements [`wincode::SchemaWrite`] and [`wincode::SchemaRead`].
/// 
/// Warning: Any enum with unique variant sizes makes the whole struct variable length. Like Option<T>
#[macro_export]
macro_rules! derive_redb_static_value {
    ($struct:ty) => {
        impl $struct {
            const FIXED_WIDTH: Option<usize> = {
                match <Self as wincode::SchemaWrite<wincode::config::DefaultConfig>>::TYPE_META {
                    wincode::TypeMeta::Dynamic => derive_redb_static_value!(@throw_variable_err for $struct),,
                    wincode::TypeMeta::Static { size, .. } => Some(size),
                }
            };
        }
        
        impl redb::Value for $struct {
            type SelfType<'a> = Self;
        
            type AsBytes<'a> =
                [u8; Self::FIXED_WIDTH.unwrap()];
        
            fn fixed_width() -> Option<usize> {
                Self::FIXED_WIDTH
            }
        
            fn from_bytes<'a>(data: &'a [u8]) -> Self::SelfType<'a>
            where
                Self: 'a,
            {
                wincode::deserialize(data).unwrap()
            }
        
            fn as_bytes<'a, 'b: 'a>(value: &'a Self::SelfType<'b>) -> Self::AsBytes<'a> {
                let mut buf = Self::AsBytes::default();
                wincode::serialize_into(&mut buf.as_mut_slice(), value).unwrap();
                buf
            }
        
            fn type_name() -> redb::TypeName {
                redb::TypeName::new(stringify!($struct))
            }
        }
    };
 
    (@throw_variable_err for $struct:ty) => {
        panic!(concat!("struct is has a variable length. Use derive_redb_dynamic_value!(", stringify!($struct), ")"))
    };
}


#[derive(Debug, Clone, Copy, wincode::SchemaWrite, wincode::SchemaRead)]
pub struct Borrowed<'a, T: 'static>(&'a T);

impl<'a, T: 'static> From<&'a T> for Borrowed<'a, T> {
    fn from(data: &'a T) -> Self {
        Self(data)
    }
}