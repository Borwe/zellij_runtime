use std::time::Duration;

use zellij_runtime::{prelude::*, register_async_plugin, spawn_in};
use zellij_tile::prelude::*;

#[derive(Default)]
struct State {
    count: u32,
    count2: u32,
}

impl ZellijPlugin for State {
    fn load(&mut self, _: std::collections::BTreeMap<String, String>) {
        spawn(get_id(), async {
            let fut = spawn_in(async {
                for i in 0..20 {
                    eprintln!("XO-{i}");
                    STATE.with_borrow_mut(|s| s.count2 += 1);
                    sleep(Duration::from_secs(1)).await;
                }
            });
            // let fut2 = spawn_in(async {
            //     for i in 0..10 {
            //         eprintln!("YO-{i}");
            //         STATE.with_borrow_mut(|s| s.count += 1);
            //         sleep(Duration::from_secs(2)).await;
            //     }
            //     "SECOND_FUT to finish".to_string()
            // });
            //let f = fut2.await;
            //println!("{f}");
            fut.await;
        });
    }

    fn update(&mut self, event: Event) -> bool {
        true
    }

    fn pipe(&mut self, pipe_message: PipeMessage) -> bool {
        false
    }

    fn render(&mut self, rows: usize, cols: usize) {
        println!("Async counter");
        println!("This counts from 1 to 10");
        println!("COUNT 1 -> {}", self.count);
        println!("This counts from 1 to 20");
        println!("COUNT 2 -> {}", self.count2);
    }
}
register_async_plugin!(State);
