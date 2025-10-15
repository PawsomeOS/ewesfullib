use crate::{collections::buffers::Buffer, prelude::*};


pub struct VarLenBuffer {
    buffer: Box<Arc<RwLock<Vec<u8>>>>
}