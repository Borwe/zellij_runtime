use std::{cell::RefCell, rc::Rc, task::Poll};

use zellij_tile::prelude::Event;

use crate::reactor::{WakerTypes, get_reactor_id, use_reactor_wakes};

struct ListenerHandle {
    obj: Rc<RefCell<Option<Event>>>,
}

impl Future for ListenerHandle {
    type Output = Event;

    fn poll(
        self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Self::Output> {
        match self.obj.borrow().as_ref() {
            None => {
                let waker = cx.waker().clone();
                use_reactor_wakes(|mut reacts| {
                    let id = get_reactor_id();
                    reacts.insert(id, WakerTypes::Listened(waker, self.obj.clone()));
                })
                .unwrap();
                Poll::Pending
            }
            Some(x) => Poll::Ready(x.clone()),
        }
    }
}

/// Function that listens for an `zellij_tile::prelude::Event and returns it asyncronously.
/// This function is recommended to only ever be called from one single task,
/// listening from multiple tasks can lead missing of events on specific tasks.
pub fn listen_events() -> impl Future<Output = Event> {
    ListenerHandle {
        obj: Rc::new(RefCell::new(None)),
    }
}
