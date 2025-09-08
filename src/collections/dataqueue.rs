use core::{pin::Pin, task::{Context, Poll}};
use crossbeam_queue::ArrayQueue;
use futures_util::{stream::{Stream}, task::AtomicWaker};

pub struct DataQueue<T> {
    queue: ArrayQueue<T>,
    waker: AtomicWaker
}

impl<T> DataQueue<T> {
    pub fn new(queue_cap: usize) -> Self {
        DataQueue { 
            queue: ArrayQueue::new(queue_cap),
            waker: AtomicWaker::new()
        }
    }

    pub fn push(&self, element: T) {
        if let Err(_) = self.queue.push(element) {} else {
            self.waker.wake();
        }
    }

    pub fn pop(&self) -> Option<T> {
        return self.queue.pop();
    }
}

impl<Item> Stream for DataQueue<Item> {
    type Item = Item;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context) -> Poll<Option<Item>> {
        // fast path
        if let Some(entry) = self.queue.pop() {
            return Poll::Ready(Some(entry));
        }

        self.waker.register(&cx.waker());
        match self.queue.pop() {
            Some(entry) => {
                self.waker.take();
                Poll::Ready(Some(entry))
            }
            None => Poll::Pending,
        }
    }
}