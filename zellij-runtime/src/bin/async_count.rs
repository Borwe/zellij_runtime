use std::time::Duration;

use zellij_runtime::{prelude::*, register_async_plugin};
use zellij_tile::prelude::*;

#[derive(Default)]
struct State {
    count: u32,
}

impl ZellijPlugin for State {
    fn load(&mut self, _: std::collections::BTreeMap<String, String>) {
        self.count = 100;
        spawn(async {
            for i in 0..10 {
                eprintln!("YO-{i}");
                STATE.with_borrow_mut(|s| s.count += 1);
                post_message_to_plugin(PluginMessage::new_to_plugin("YOLO", "YOBO"));
                sleep(Duration::from_secs(5)).await;
            }
        });
    }

    fn update(&mut self, event: Event) -> bool {
        true
    }

    fn pipe(&mut self, pipe_message: PipeMessage) -> bool {
        false
    }

    fn render(&mut self, rows: usize, cols: usize) {
        println!("COUNTER THAT COUNTS TO 10");
        println!("{}", self.count);
    }
}
register_async_plugin!(State);
