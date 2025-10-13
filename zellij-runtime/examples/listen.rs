use std::time::Duration;

use zellij_runtime::prelude::*;
use zellij_tile::prelude::*;

#[derive(Default)]
struct State {
    listened_events: u32,
    done: bool,
}

async fn add_state_if_yolo(x: String, y: String) -> bool {
    let mut ended = false;
    if x == "YOLO" && y == "YOLO" {
        STATE.with_borrow_mut(|s| {
            s.listened_events += 1;
        });
        eprintln!("ZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZ");
        call_render().await;
    } else {
        eprintln!("NOOOOO x: {x} y: {y}");
    }
    if STATE.with_borrow(|s| s.listened_events) == 10 {
        ended = true;
    }
    ended
}

impl ZellijPlugin for State {
    fn load(&mut self, _configuration: std::collections::BTreeMap<String, String>) {
        self.listened_events = 0;
        spawn(None, async {
            call_render().await;
            let spawn_events_fut = spawn_in(async {
                for _ in 0..10 {
                    sleep(Duration::from_millis(1000 / 10)).await;
                    post_message_to_plugin(PluginMessage::new_to_plugin("YOLO", "YOLO"));
                }
            });

            let second_fut = spawn_in(async {
                loop {
                    match listen_events().await {
                        Event::CustomMessage(x, y) => {
                            eprintln!("SECOND_FUT");
                            if add_state_if_yolo(x, y).await {
                                break;
                            };
                        }
                        _ => eprintln!("FUCKING"),
                    }
                }
            });

            futures::join!(second_fut, spawn_events_fut);
            STATE.with_borrow_mut(|s| {
                if s.listened_events >= 10 {
                    s.done = true;
                }
            });
            call_render().await
        });
    }

    fn render(&mut self, _rows: usize, _cols: usize) {
        println!("We have two concurrent tasks.\n");
        println!("One of the tasks generates the\n specific events 10 times a second.\n");
        println!(
            "The other tasks listens,\n only 1 task should ever be responsible for listening\n\n"
        );
        println!("Total count should add up to 10 when done");
        println!("COUNT -> {}", self.listened_events);
        if self.done {
            println!("DONE");
        }
    }
}

register_async_plugin!(State);
