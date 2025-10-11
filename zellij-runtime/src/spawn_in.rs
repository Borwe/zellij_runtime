use std::{
    cell::RefCell,
    marker::PhantomData,
    pin::Pin,
    rc::Rc,
    task::{Context, Poll},
};

use crate::{
    Task,
    reactor::{WakerTypes, get_reactor_id},
    spawn, use_reactor_wakes,
};

pub struct JoinHandle<T> {
    fut: RefCell<Vec<Task>>,
    val: &'static mut usize,
    typ: PhantomData<T>,
}

impl<T> JoinHandle<T> {
    fn new(fut: Box<dyn Future<Output = ()>>, val: &'static mut usize) -> Self {
        Self {
            fut: RefCell::new(vec![fut]),
            val,
            typ: PhantomData,
        }
    }
}

impl<T: Clone> Future for JoinHandle<T> {
    type Output = T;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> std::task::Poll<Self::Output> {
        //we check if we've spawned the future, if we did, then it won't
        // exist in here.
        if !self.fut.borrow().is_empty() {
            let mut box_fut = self.fut.borrow_mut().pop().unwrap();
            spawn(None, {
                let cx_copy = cx.waker().clone();
                async move {
                    let fut = unsafe { Pin::new_unchecked(box_fut.as_mut()) };
                    fut.await;
                    cx_copy.wake_by_ref();
                }
            });
            return Poll::Pending;
        }

        //get T from pointer to pointer to T
        if *self.val != 0 {
            let ptr_loc = unsafe { Box::from_raw(*self.val as *mut T) };
            let refr = unsafe { (*self.val as *mut T).as_ref().unwrap().clone() };
            Poll::Ready(refr)
        } else {
            Poll::Pending
        }
    }
}

/// Spawns an awaitable async task that runs concurrently
/// , the async function passed into it must be Clonable and be Syncable.
pub fn spawn_in<T: Default + Clone + Sync + 'static, F: Future<Output = T> + 'static>(
    future: F,
) -> Box<JoinHandle<T>> {
    let bx = Box::leak(Box::<usize>::new(0));
    let loc = bx as *mut usize;
    let handle = Box::new(JoinHandle::new(
        {
            Box::new(async move {
                let result = Box::new(future.await);
                let leaked = Box::leak(result);
                unsafe {
                    let loc_ref = loc.as_mut().unwrap();
                    *loc_ref = core::ptr::from_mut(leaked).addr();
                }
            })
        },
        bx,
    ));
    handle
}
