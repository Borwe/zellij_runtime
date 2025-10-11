use std::task::Poll;

use zellij_tile::{prelude::PluginMessage, shim::post_message_to_plugin};

use crate::{
    reactor::{WakerTypes, get_reactor_id},
    use_reactor_wakes,
};

pub(crate) const RENDER: &'static str = "RENDER_CALL";

struct CallRender(bool);

impl Future for CallRender {
    type Output = ();

    fn poll(
        self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Self::Output> {
        if !self.0 {
            let waker = cx.waker().clone();
            use_reactor_wakes(|mut reacts| {
                let id = get_reactor_id();
                reacts.insert(id, WakerTypes::Resumed(waker))
            })
            .unwrap();
            self.get_mut().0 = true;
            post_message_to_plugin(PluginMessage::new_to_plugin(RENDER, RENDER));
            Poll::Pending
        } else {
            Poll::Ready(())
        }
    }
}

/// Call this to allow the render function of the plugin
/// to be called in between your async task
pub fn call_render() -> impl Future<Output = ()> {
    CallRender(false)
}
