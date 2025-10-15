use core::ops::{Deref, DerefMut};

use crate::prelude::*;

type BoxedInner<T> = Box<LinkedListInner<T>>;

pub struct LinkedList<T> {
    first: Option<BoxedInner<T>>,
    last: Option<BoxedInner<T>>
}

impl<T> LinkedList<T> where T : Clone {
    pub fn new() -> Self {
        Self { first: None, last: None }
    }

    pub fn push(&mut self, element: Box<T>) {
        let node = Box::new(LinkedListInner::new(element, None, None));
        if let Some(parent) = &mut self.last {
            let node_ref = node.as_ref();
            parent.next_cell = Some(Box::new(node_ref.clone()));
            self.last = Some(node);
        } else {
            self.first = Some(node.clone());
            self.last = Some(node);
        }
    }
}

#[derive(Clone)]
pub struct LinkedListInner<T> {
    cell: Box<T>,
    pub next_cell: Option<BoxedInner<T>>,
    pub previous_cell: Option<BoxedInner<T>>
}

impl<T> LinkedListInner<T> {
    pub fn new(cell: Box<T>, previous: Option<BoxedInner<T>>, next: Option<BoxedInner<T>>) -> Self {
        Self { cell: cell, next_cell: next, previous_cell: previous }
    }
}

impl<T> Deref for LinkedListInner<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.cell }
}

impl<T> DerefMut for LinkedListInner<T> {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.cell }
}