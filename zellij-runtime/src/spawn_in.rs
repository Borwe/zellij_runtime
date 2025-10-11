use std::{
    cell::RefCell,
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
    val: Rc<RefCell<Option<T>>>,
}

impl<T> JoinHandle<T> {
    fn new(fut: Box<dyn Future<Output = ()>>, val: Rc<RefCell<Option<T>>>) -> Self {
        Self {
            fut: RefCell::new(vec![fut]),
            val,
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
        if self.val.borrow().is_none() {
            //post_message_to_plugin(PluginMessage::new_to_plugin(WAKE, WAKE));
            let waker = cx.waker().clone();
            use_reactor_wakes(|mut reacts| {
                let id = get_reactor_id();
                reacts.insert(id, WakerTypes::Resumed(waker))
            })
            .unwrap();
            Poll::Pending
        } else {
            if let Some(refr) = self.val.borrow().as_ref() {
                let val: T = (*refr).clone();
                Poll::Ready(val)
            } else {
                unreachable!("Should never arrive here");
            }
        }
    }
}

/// Spawns an awaitable async task that runs concurrently
/// , the async function passed into it must be Clonable and be Syncable.
pub fn spawn_in<T: Default + Clone + Sync + 'static, F: Future<Output = T> + 'static>(
    future: F,
) -> JoinHandle<T> {
    let rc = Rc::<RefCell<Option<T>>>::default();
    let handle = JoinHandle::new(
        {
            let copy = rc.clone().clone();
            Box::new(async move {
                let result = future.await;
                copy.borrow_mut().replace(result);
            })
        },
        rc,
    );
    handle
}
