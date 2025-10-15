use crate::prelude::*;
use errors::*;

pub mod fixedbuffer;
pub mod varlenbuffer;
pub mod errors;

pub trait Buffer<T> : From<Box<[u8]>> + From<Vec<u8>> where T : Clone {
    fn push(&mut self, element: T) -> Result<()>;
    fn push_several(&mut self, elements: &[T]) -> Result<()> {
        for element in elements {
            self.push(element.clone())?;
        }
        Ok(())
    }
    
    fn pop(&mut self) -> Result<T>;
    fn pop_several(&mut self, count: usize, buffer: &mut [T]) -> Result<usize> {
        let mut rows_read = 0;
        for idx in 0..count {
            buffer[idx] = self.pop()?;
            rows_read = rows_read + 1;
        }
        Ok(rows_read)
    }

    fn read(&mut self) -> Result<T>;
    fn read_several(&mut self, count: usize, buffer: &mut [T]) -> Result<usize> {
        let mut rows_read = 0;
        for idx in 0..count {
            buffer[idx] = self.read()?;
            rows_read = rows_read + 1;
        }
        Ok(rows_read)
    }
}