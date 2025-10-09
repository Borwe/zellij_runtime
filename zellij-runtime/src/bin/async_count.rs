use std::time::Duration;

use zellij_runtime::{prelude::*, register_async_plugin, spawn_in};
use zellij_tile::prelude::*;

#[derive(Default)]
struct State {
    count: u32,
    count_result: String,
    count2: u32,
    count2_result: String,
}

impl ZellijPlugin for State {
    fn load(&mut self, _: std::collections::BTreeMap<String, String>) {
        self.count2_result = "Running count 2 to 20...".to_string();
        self.count_result = "Running count 1 to 10...".to_string();
        spawn(None, async {
            let count2_fut = spawn_in(async {
                for _ in 0..20 {
                    STATE.with_borrow_mut(|s| s.count2 += 1);
                    call_render().await;
                    sleep(Duration::from_secs(1)).await;
                }
                "DONE With Count2".to_string()
            });
            let count_fut = spawn_in(async {
                for _ in 0..10 {
                    STATE.with_borrow_mut(|s| s.count += 1);
                    call_render().await;
                    sleep(Duration::from_secs(2)).await;
                }
                "Done with Count1".to_string()
            });
            let count_result = count_fut.await;
            let count2_fut_result = count2_fut.await;
            STATE.with_borrow_mut(|s| {
                s.count2_result = count2_fut_result;
                s.count_result = count_result;
            });
        });
    }

    fn update(&mut self, _event: Event) -> bool {
        true
    }

    fn pipe(&mut self, _pipe_message: PipeMessage) -> bool {
        false
    }

    fn render(&mut self, _rows: usize, _cols: usize) {
        println!("Async Counter Example:");
        println!("{}", self.count_result);
        println!("Count 1 -> {}", self.count);
        println!("");
        println!("{}", self.count2_result);
        println!("Count 2 -> {}", self.count2);
    }
}
register_async_plugin!(State);
