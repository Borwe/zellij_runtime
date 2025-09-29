use std::{thread, time::Duration};

use serde::{Deserialize, Serialize};
use zellij_tile::prelude::*;

#[derive(Default, Serialize, Deserialize)]
struct CountWorker {}

impl<'a> ZellijWorker<'a> for CountWorker {
    fn on_message(&mut self, message: String, payload: String) {
        STATE.with(|state| {
            let count = &mut state.borrow_mut().count;
            if *count < 10 {
                thread::sleep(Duration::from_secs(1));
                *count += 1;
                post_message_to_plugin(PluginMessage::new_to_plugin(
                    &format!("{message}-{}", *count),
                    &format!("{payload}-{}", *count),
                ));
            }
        })
    }
}

register_worker!(CountWorker, count_worker, COUNT_WORKER);

#[derive(Default)]
struct State {
    count: u32,
    output: String,
}

impl ZellijPlugin for State {
    fn load(&mut self, configuration: std::collections::BTreeMap<String, String>) {
        subscribe(&vec![EventType::CustomMessage]);
        post_message_to(PluginMessage::new_to_worker("count", "Start", "Hehe"));
    }

    fn update(&mut self, event: Event) -> bool {
        match event {
            Event::CustomMessage(x, y) => {
                self.output = format!("{x}-{y}");
                post_message_to(PluginMessage::new_to_worker("count", "Going", "Hehe"));
                return true;
            }
            _ => {}
        }
        false
    }

    fn pipe(&mut self, pipe_message: PipeMessage) -> bool {
        false
    }

    fn render(&mut self, rows: usize, cols: usize) {
        println!("COUNTER THAT COUNTS TO 10");
        println!("{}", self.output);
    }
}
register_plugin!(State);
