use zellij_tile::prelude::*;

#[derive(Default)]
struct State {}

impl ZellijPlugin for State {
    fn load(&mut self, configuration: std::collections::BTreeMap<String, String>) {}

    fn update(&mut self, event: Event) -> bool {
        true
    }

    fn pipe(&mut self, pipe_message: PipeMessage) -> bool {
        false
    }

    fn render(&mut self, rows: usize, cols: usize) {
        println!("YOLOOOOOOOOOOO");
    }
}
register_plugin!(State);
