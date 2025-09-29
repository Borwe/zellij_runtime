use serde::{Deserialize, Serialize};
use zellij_tile::prelude::*;

#[derive(Default, Serialize, Deserialize)]
struct CountWorker {}

impl<'a> ZellijWorker<'a> for CountWorker {
    fn on_message(&mut self, message: String, payload: String) {}
}

register_worker!(CountWorker, count_worker, COUNT_WORKER);

#[derive(Default)]
struct State {}

impl ZellijPlugin for State {
    fn load(&mut self, configuration: std::collections::BTreeMap<String, String>) {
        subscribe(&vec![EventType::CustomMessage]);
    }

    fn update(&mut self, event: Event) -> bool {
        false
    }

    fn pipe(&mut self, pipe_message: PipeMessage) -> bool {
        false
    }

    fn render(&mut self, rows: usize, cols: usize) {}
}
register_plugin!(State);
