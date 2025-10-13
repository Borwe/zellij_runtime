use std::{
    cell::RefCell, collections::HashMap, rc::Rc, sync::{
        atomic::{AtomicU32, Ordering}, Mutex, MutexGuard
    }, task::{Wake, Waker}
};

use zellij_tile::prelude::Event;

use crate::use_ready_tasks;

pub(crate) static mut REACTOR_NEXT_ID: *mut AtomicU32 = 0 as *mut _;

pub struct MyWaker {
    id: u32,
}

impl MyWaker {
    pub fn new(id: u32) -> Self {
        Self { id }
    }
}

impl Wake for MyWaker {
    fn wake(self: std::sync::Arc<Self>) {
        use_ready_tasks(|tsks| {
            tsks.push(self.id);
        })
        .unwrap()
    }
}

pub fn get_reactor_id() -> u32 {
    unsafe {
        let id = (*REACTOR_NEXT_ID).load(Ordering::Acquire);
        (*REACTOR_NEXT_ID).fetch_add(1, Ordering::Release);
        id
    }
}

pub enum WakerTypes {
    Timed(Waker),
    Resumed(Waker),
    Listened(Waker, Rc<RefCell<Option<Event>>>)
}

pub(crate) static mut REACTOR_WAKES: *mut Mutex<HashMap<u32, WakerTypes>> = 0 as *mut _;

pub(crate) fn use_reactor_wakes<'a, R, F: FnOnce(MutexGuard<'a, HashMap<u32, WakerTypes>>) -> R>(
    func: F,
) -> Option<R> {
    unsafe {
        if REACTOR_WAKES as usize == 0 {
            eprintln!("Didn't allocate REACTOR_WAKES before use");
            None
        } else {
            match (*REACTOR_WAKES).lock().map(|reactors| func(reactors)) {
                Ok(x) => Some(x),
                _ => None,
            }
        }
    }
}
