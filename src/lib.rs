#![cfg_attr(not(feature = "std"), no_std)]

pub mod collections;
pub mod bitwise;

pub(crate) mod prelude;

#[cfg(not(feature = "std"))]
extern crate alloc;

#[cfg(test)]
mod tests {
    
}
