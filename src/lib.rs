use std::thread;
use std::sync::mpsc::{channel, Sender, Receiver};

// T is the result of whatever functions are called by the threadpool
// This could be refactored to be an Option<T> instead of locking a ThreadPool<T> to a resultant
// type
pub struct ThreadPool<T>
where
    T: Send + 'static
{
    // store threads
    workers: Vec<Worker<T>>,
    // have way to send functiosn to the threads via channel
    sender: Option<Sender<Task<T>>>,
}

type Task<T> = Box<dyn FnOnce() -> T + Send + 'static>;

impl<T> ThreadPool<T>
where
    T: Send + 'static
{

}

pub struct Worker<T> {
    id: usize,
    // thread, join handle
    thread: thread::JoinHandle<T>,
}
