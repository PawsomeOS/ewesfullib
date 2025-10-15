#[cfg(feature = "std")]
pub use std::sync::Arc;

#[cfg(not(feature = "std"))]
pub use alloc::{boxed::Box, vec::Vec, sync::Arc};

pub use spin::{RwLock, Mutex, MutexGuard};