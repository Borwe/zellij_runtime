use std::{
    collections::HashMap,
    io::Write,
    pin::{Pin, pin},
    process::Stdio,
    ptr::NonNull,
    sync::{
        Arc, Mutex, MutexGuard, Once,
        atomic::{AtomicU32, Ordering},
    },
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
#[used]
pub static INIT: Once = Once::new();
#[used]
//holds tasks that can be run
pub static mut TASKS: *mut Mutex<HashMap<u32, Task>> = 0 as *mut _;
///contains id of Futures that are ready to be runned
#[used]
pub static mut READY_TASKS: *mut Mutex<Vec<u32>> = 0 as *mut _;
///contains id and address to where Pinned Future is in memory
#[used]
pub static mut NEXT_ID: *mut AtomicU32 = 0 as *mut _;

fn use_ready_tasks<'a, R, F: FnOnce(MutexGuard<'a, Vec<u32>>) -> R>(func: F) -> Option<R> {
    unsafe {
        if READY_TASKS as usize == 0 {
            eprintln!("Plugin wasn't created via zellij_runtime::register_async_plugin");
            None
        } else {
            match (*READY_TASKS).lock().map(|mut readys| func(readys)) {
                Ok(u) => Some(u),
                _ => None,
            }
        }
    }
}

fn use_tasks<'a, U, F: FnOnce(MutexGuard<'a, HashMap<u32, Task>>) -> U>(func: F) -> Option<U> {
    unsafe {
        if TASKS as usize == 0 {
            eprintln!("Plugin didn't call init on zellij_runtime");
            None
        } else {
            match (*TASKS).lock().map(func) {
                Ok(u) => Some(u),
                _ => None,
            }
        }
    }
}

#[derive(Default, Serialize, Deserialize)]
struct ZellijRuntimeWorker {}

impl<'a> ZellijWorker<'a> for ZellijRuntimeWorker {
    fn on_message(&mut self, message: String, payload: String) {
        //eprintln!("GOT MESSAGE-{message}");
        // match message.as_str() {
        //     SET_TIME => {
        //         // let wait_time: u32 = payload.parse().unwrap();
        //         // self.wait_time = wait_time;
        //     }
        //     WAKE => {}
        //     _ => {
        //         eprintln!("Invalid message recieved by ZellijRuntime Worker");
        //         return;
        //     }
        // }

        // eprintln!("Y0000006666 ready:{}", self.ready_queue.len());
        // while let Some(id) = self.ready_queue.pop() {
        //     if let Some(mut fut) = use_tasks(|mut tsks| {
        //         eprintln!("Y0000005555");
        //         tsks.remove(&id).unwrap()
        //     }) {
        //         let waker: Waker = Arc::new(MyWaker::new(id)).into();
        //         let mut context = Context::from_waker(&waker);

        //         let mut pinned = unsafe { Pin::new_unchecked(fut.as_mut()) };
        //         match pinned.as_mut().poll(&mut context) {
        //             std::task::Poll::Pending => {
        //                 let _ = use_tasks(|mut tsks| {
        //                     assert_eq!(tsks.insert(id, fut).is_none(), true);
        //                 })
        //                 .unwrap();
        //             }
        //             _ => {}
        //         };
        //     }
        // }
    }
}

register_worker!(
    ZellijRuntimeWorker,
    zellij_runtime_worker,
    ZELLIJ_RUNTIME_WORKER
);

#[macro_export]
macro_rules! register_async_plugin {
    ($t:ty) => {
        thread_local! {
            static STATE: std::cell::RefCell<$t> = std::cell::RefCell::new(Default::default());
        }

        fn main() {
            // Register custom panic handler
            std::panic::set_hook(Box::new(|info| {
                report_panic(info);
            }));
        }

        #[unsafe(no_mangle)]
        fn load() {
            use std::{collections::HashMap, sync::Mutex};
            use zellij_runtime::prelude::*;
            INIT.call_once(|| unsafe {
                if TASKS as usize == 0 {
                    let tasks = Box::new(Mutex::new(HashMap::default()));
                    let ready_tasks = Box::new(Mutex::new(Vec::default()));
                    let next_id = Box::new(core::sync::atomic::AtomicU32::new(0));
                    NEXT_ID = Box::leak(next_id) as *mut _;
                    TASKS = Box::leak(tasks) as *mut _;
                    READY_TASKS = Box::leak(ready_tasks) as *mut _;
                    eprintln!("SETUP TASKS");
                }
            });
            zellij_tile::shim::subscribe(&[
                EventType::Timer,
                EventType::CustomMessage,
                EventType::Key,
            ]);
            STATE.with(|state| {
                use std::collections::BTreeMap;
                use std::convert::TryFrom;
                use std::convert::TryInto;
                use zellij_tile::shim::plugin_api::action::ProtobufPluginConfiguration;
                use zellij_tile::shim::prost::Message;
                let protobuf_bytes: Vec<u8> = zellij_tile::shim::object_from_stdin().unwrap();
                let protobuf_configuration: ProtobufPluginConfiguration =
                    ProtobufPluginConfiguration::decode(protobuf_bytes.as_slice()).unwrap();
                let plugin_configuration: BTreeMap<String, String> =
                    BTreeMap::try_from(&protobuf_configuration).unwrap();
                state.borrow_mut().load(plugin_configuration);
            });
        }

        #[unsafe(no_mangle)]
        pub fn update() -> bool {
            let err_context = "Failed to deserialize event";
            use std::convert::TryInto;
            use zellij_tile::shim::plugin_api::event::ProtobufEvent;
            use zellij_tile::shim::prost::Message;
            STATE.with(|state| {
                let protobuf_bytes: Vec<u8> = zellij_tile::shim::object_from_stdin().unwrap();
                let protobuf_event: ProtobufEvent =
                    ProtobufEvent::decode(protobuf_bytes.as_slice()).unwrap();
                let event: zellij_tile::prelude::Event = protobuf_event.try_into().unwrap();
                zellij_runtime::wake(event.clone());
                state.borrow_mut().update(event)
            })
        }

        #[unsafe(no_mangle)]
        pub fn pipe() -> bool {
            let err_context = "Failed to deserialize pipe message";
            use std::convert::TryInto;
            use zellij_tile::shim::plugin_api::pipe_message::ProtobufPipeMessage;
            use zellij_tile::shim::prost::Message;
            STATE.with(|state| {
                let protobuf_bytes: Vec<u8> = zellij_tile::shim::object_from_stdin().unwrap();
                let protobuf_pipe_message: ProtobufPipeMessage =
                    ProtobufPipeMessage::decode(protobuf_bytes.as_slice()).unwrap();
                let pipe_message = protobuf_pipe_message.try_into().unwrap();
                state.borrow_mut().pipe(pipe_message)
            })
        }

        #[unsafe(no_mangle)]
        pub fn render(rows: i32, cols: i32) {
            STATE.with(|state| {
                state.borrow_mut().render(rows as usize, cols as usize);
            });
        }

        #[unsafe(no_mangle)]
        pub fn plugin_version() {
            println!("{}", zellij_tile::prelude::VERSION);
        }
    };
}

pub fn init() {}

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
    };

    {
        use_ready_tasks(|mut readys| {
            eprintln!("Y0000006666 ready:{}", readys.len());
            while let Some(id) = readys.pop() {
                if let Some(mut fut) = use_tasks(|mut tsks| {
                    eprintln!("Y0000005555");
                    tsks.remove(&id).unwrap()
                }) {
                    let waker: Waker = Arc::new(MyWaker::new(id)).into();
                    let mut context = Context::from_waker(&waker);

                    let mut pinned = unsafe { Pin::new_unchecked(fut.as_mut()) };
                    match pinned.as_mut().poll(&mut context) {
                        std::task::Poll::Pending => {
                            let _ = use_tasks(|mut tsks| {
                                assert_eq!(tsks.insert(id, fut).is_none(), true);
                            })
                            .unwrap();
                        }
                        _ => {}
                    };
                }
            }
        });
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
    unsafe {
        let id = (*NEXT_ID).load(Ordering::Acquire);
        let fut = Box::new(future);
        use_tasks(|mut tsks| {
            assert_eq!(tsks.insert(id, fut).is_none(), true);
        })
        .unwrap();
        use_ready_tasks(|mut readys| readys.push(id)).unwrap();
        eprintln!(
            "ADDED TASK, length: {}",
            use_ready_tasks(|readys| { readys.len() }).unwrap()
        );
        (*NEXT_ID).fetch_add(1, Ordering::Release);
    };
}
