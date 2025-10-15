use crate::prelude::*;

pub struct Tree<T> {
    branch_size: usize,
    nodes: Vec<Entry<T>>
}

enum Entry<T> {
    Leaf(Box<T>),
    Branch(Vec<Box<Entry<T>>>)   
}

impl<T> Tree<T> {
    pub fn new(branch_size: usize) -> Self {
        Self {
            branch_size: branch_size,
            nodes: Vec::new()
        }
    }
}