use std::{
    task::Poll,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use zellij_tile::shim::{self};

use crate::reactor::{WakerTypes, get_reactor_id, use_reactor_wakes};

struct Sleeper {
    duration: u128,
    started: u128,
}

impl Future for Sleeper {
    type Output = ();

    fn poll(
        self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Self::Output> {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let diff = now.as_millis() - self.started;
        match diff >= self.duration {
            true => {
                // eprintln!(
                //     "DONE SLEEP START:{} NOW:{} DIFF:{}",
                //     self.started,
                //     now.as_millis(),
                //     diff,
                // );
                Poll::Ready(())
            }
            false => {
                let secs = (self.duration - diff) as f64 / 1000.0;
                // eprintln!("SLEEPING MORE FOR {secs}");
                shim::set_timeout(secs);
                let waker = cx.waker().clone();
                use_reactor_wakes(|mut reacts| {
                    let id = get_reactor_id();
                    reacts.insert(id, WakerTypes::Timed(waker))
                })
                .unwrap();
                Poll::Pending
            }
        }
    }
}

/// Non-blocking sleep for a Duration provided
pub fn sleep(duration: Duration) -> impl Future<Output = ()> {
    let start = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    Sleeper {
        duration: duration.as_millis(),
        started: start.as_millis(),
    }
}
