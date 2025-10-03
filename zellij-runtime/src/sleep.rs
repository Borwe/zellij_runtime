use std::{
    ops::Deref,
    task::Poll,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use zellij_tile::{
    prelude::PluginMessage,
    shim::{self, post_message_to, post_message_to_plugin},
};

use crate::{WAKE_FROM_WORKER, ZELLIJ_RUNIME_WORKER_NAME};

struct Sleeper {
    duration: Duration,
    started: Duration,
}

impl Future for Sleeper {
    type Output = ();

    fn poll(
        self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Self::Output> {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let left = now.saturating_sub(self.started);
        match left {
            Duration::ZERO => Poll::Ready(()),
            _ => {
                let secs = left.as_secs_f64();
                shim::set_timeout(secs);
                Poll::Pending
            }
        }
    }
}

pub fn sleep(duration: Duration) -> impl Future<Output = ()> {
    let start = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let sleep = Sleeper {
        duration,
        started: start,
    };
    sleep
}
