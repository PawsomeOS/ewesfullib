use crate::{collections::buffers::Buffer, prelude::*};
use super::errors::*;

pub struct FixedBuffer<T> {
    buffer: Box<Arc<Mutex<[T]>>>,
    size: usize,
    read_cursor: Mutex<usize>,
    write_cursor: Mutex<usize>,
}

impl<T> Buffer<T> for FixedBuffer<T> where T : Clone  {
    fn push(&mut self, element: T) -> Result<()> {
        let mut buffer = self.buffer.lock();
        let mut write_cursor = self.write_cursor.lock();

        buffer[*write_cursor] = element;
        *write_cursor = *write_cursor + 1;
        Ok(())
    }

    fn pop(&mut self) -> Result<T> {
        let mut buffer = self.buffer.lock();
        let mut write_cursor = self.write_cursor.lock();

        let r = &buffer[*write_cursor - 1];
        *write_cursor = *write_cursor - 1;

        Ok(r.clone())
    }

    fn read(&mut self) -> Result<T> {
        let buffer = self.buffer.lock();
        let mut read_cursor = self.write_cursor.lock();

        let data_ready = {
            let write_cursor = self.write_cursor.lock();
            (*write_cursor > *read_cursor)
        };

        if !data_ready {
            return Err(Errors::NoDataAvailable);
        }

        let r = &buffer[*read_cursor];
        *read_cursor = *read_cursor + 1;

        Ok(r.clone())
    }
}

impl<T> From<Box<[u8]>> for FixedBuffer<T> {
    fn from(value: Box<[u8]>) -> Self {
        todo!()
    }
}

impl<T> From<Vec<u8>> for FixedBuffer<T> {
    fn from(value: Vec<u8>) -> Self {
        todo!()
    }
}