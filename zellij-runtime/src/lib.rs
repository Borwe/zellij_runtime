use std::{
    collections::HashMap,
    io::Write,
    pin::{Pin, pin},
    process::Stdio,
    ptr::NonNull,
    sync::{Arc, Mutex, MutexGuard, Once},
    task::{Context, Wake, Waker},
    time::Duration,
};

use serde::{Deserialize, Serialize, de::Visitor, ser::SerializeSeq};
use zellij_tile::prelude::*;

pub mod prelude;
pub mod sleep;

pub const ZELLIJ_RUNIME_WORKER_NAME: &'static str = "zellij_runtime";

const SET_TIME: &'static str = "SET_TIME";
//For when plugin wakes up worker
const WAKE: &'static str = "WAKE";
///For when worker wakes up plugin update method
const WAKE_FROM_WORKER: &'static str = "WAKE_WAKER";

struct MyWaker {
    id: u32, //id of task
}

impl MyWaker {
    fn new(id: u32) -> Self {
        Self { id }
    }
}

impl Wake for MyWaker {
    fn wake(self: std::sync::Arc<Self>) {}
}

type Task = Box<dyn Future<Output = ()>>;
static INIT: Once = Once::new();
static mut TASKS: *mut Mutex<HashMap<u32, Task>> = std::ptr::null_mut();

fn get_tasks<'a, U, F: FnOnce(MutexGuard<'a, HashMap<u32, Task>>) -> U>(x: F) -> Option<U> {
    unsafe {
        if TASKS == std::ptr::null_mut() {
            eprintln!("Plugin didn't call init on zellij_runtime");
            None
        } else {
            match (*TASKS).lock().map(x) {
                Ok(u) => Some(u),
                _ => None,
            }
        }
    }
}

#[derive(Default, Serialize, Deserialize)]
struct ZellijRuntimeWorker {
    ///contains id of Futures that are ready to be runned
    ready_queue: Vec<u32>,
    ///contains id and address to where Pinned Future is in memory
    next_id: u32,
    wait_time: u32,
}

impl<'a> ZellijWorker<'a> for ZellijRuntimeWorker {
    fn on_message(&mut self, message: String, payload: String) {
        //eprintln!("GOT MESSAGE-{message}");
        match message.as_str() {
            SET_TIME => {
                let wait_time: u32 = payload.parse().unwrap();
                self.wait_time = wait_time;
            }
            WAKE => {}
            _ => {
                eprintln!("Invalid message recieved by ZellijRuntime Worker");
                return;
            }
        }

        eprintln!("Y0000006666 ready:{}", self.ready_queue.len());
        while let Some(id) = self.ready_queue.pop() {
            if let Some(mut fut) = get_tasks(|mut tsks| {
                eprintln!("Y0000005555");
                tsks.remove(&id).unwrap()
            }) {
                let waker: Waker = Arc::new(MyWaker::new(id)).into();
                let mut context = Context::from_waker(&waker);

                let mut pinned = unsafe { Pin::new_unchecked(fut.as_mut()) };
                match pinned.as_mut().poll(&mut context) {
                    std::task::Poll::Pending => {
                        let _ = get_tasks(|mut tsks| {
                            assert_eq!(tsks.insert(id, fut).is_none(), true);
                        })
                        .unwrap();
                    }
                    _ => {}
                };
            }
        }
    }
}

macro_rules! register_async_worker {
    ($worker:ty, $worker_name:ident, $worker_static_name:ident) => {
        // persist worker state in memory in a static variable
        thread_local! {
            static $worker_static_name: std::cell::RefCell<$worker> = std::cell::RefCell::new(Default::default());
        }
        #[unsafe(no_mangle)]
        pub extern "C" fn $worker_name() {
            use zellij_tile::shim::plugin_api::message::ProtobufMessage;
            use zellij_tile::shim::prost::Message;
            let worker_display_name = std::stringify!($worker_name);
            let protobuf_bytes: Vec<u8> = $crate::shim::object_from_stdin()
                .unwrap();
            let protobuf_message: ProtobufMessage = ProtobufMessage::decode(protobuf_bytes.as_slice())
                .unwrap();
            let message = protobuf_message.name;
            let payload = protobuf_message.payload;
            $worker_static_name.with(|worker_instance| {
                let mut worker_instance = worker_instance.borrow_mut();
                worker_instance.on_message(message, payload);
            });
         }
     }
}

register_async_worker!(
    ZellijRuntimeWorker,
    zellij_runtime_worker,
    ZELLIJ_RUNTIME_WORKER
);

/// Initialize the runtime with the time in milliseconds
/// you would want it to wait before polling when there's
/// no ready Futures in the queue yet
pub fn init(wait: u32) {
    subscribe(&[
        EventType::Timer,
        EventType::CustomMessage,
        EventType::Key,
        EventType::Visible,
    ]);
    INIT.call_once(|| unsafe {
        if TASKS == std::ptr::null_mut() {
            let tasks = Box::new(Mutex::new(HashMap::default()));
            TASKS = Box::leak(tasks) as *mut _;
        }
    });
}

/// Wake the runtime, which handles runtime specific events
/// , best to be called from the <b>ZellijPlugin::update</b> function
pub fn wake(event: Event) -> bool {
    match event {
        Event::CustomMessage(x, y) => {
            eprintln!("GOTTEN-> {x}- {y}");
        }
        Event::Timer(_) => {
            eprintln!("WOKEN UP BY TIME BABY");
        }
        _ => {}
    }
    post_message_to(PluginMessage::new_to_worker(
        ZELLIJ_RUNIME_WORKER_NAME,
        WAKE,
        WAKE,
    ));
    true
}

/// Spawn a new async activity
pub fn spawn<F: Future<Output = ()> + 'static>(future: F) {
    ZELLIJ_RUNTIME_WORKER.with_borrow_mut(|runtime| {
        let id = runtime.next_id;
        let fut = Box::new(future);
        get_tasks(|mut tsks| {
            assert_eq!(tsks.insert(id, fut).is_none(), true);
        })
        .unwrap();
        runtime.ready_queue.push(id);
        eprintln!("ADDED TASK, length: {}", runtime.ready_queue.len());
        runtime.next_id += 1;
    });
}
