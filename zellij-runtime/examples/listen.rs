use zellij_runtime::prelude::*;
use zellij_tile::prelude::*;

#[derive(Default)]
struct State {
    listened_events: u32,
    done: bool,
}

impl ZellijPlugin for State {
    fn load(&mut self, _configuration: std::collections::BTreeMap<String, String>) {
        spawn(None, async {
            call_render().await;
        });
    }

    fn update(&mut self, _event: Event) -> bool {
        false
    }

    fn pipe(&mut self, _pipe_message: PipeMessage) -> bool {
        false
    }

    fn render(&mut self, _rows: usize, _cols: usize) {
        println!("We have to concurrent tasks listening for a specific event");
        println!("One of the tasks generates the specific events 5 times a second");
        println!("Total count should add up to 10 when done");
        println!("COUNT -> {}", self.listened_events);
        if self.done {
            println!("DONE");
        }
    }
}

register_async_plugin!(State);
