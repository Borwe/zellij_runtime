use std::{
    cell::RefCell,
    collections::HashMap,
    pin::Pin,
    rc::Rc,
    sync::{
        Arc, Mutex, MutexGuard, Once,
        atomic::{AtomicU32, Ordering},
    },
    task::{Context, Poll, Waker},
};

use reactor::{
    MyWaker, REACTOR_NEXT_ID, REACTOR_WAKES, WakerTypes, get_reactor_id, use_reactor_wakes,
};
use serde::{Deserialize, Serialize};
use update::RENDER;
use zellij_tile::prelude::*;

pub mod prelude;
pub mod reactor;
pub mod sleep;
pub mod update;

pub const ZELLIJ_RUNIME_WORKER_NAME: &'static str = "zellij_runtime";

//For when plugin wakes up worker
const WAKE: &'static str = "WAKE";
///For when worker wakes up plugin update method
const WAKE_FROM_WORKER: &'static str = "WAKE_WAKER";

type Task = Box<dyn Future<Output = ()>>;
#[used]
static INIT: Once = Once::new();
#[used]
//holds tasks that can be run
static mut TASKS: *mut Mutex<HashMap<u32, Task>> = 0 as *mut _;
///contains id of Futures that are ready to be runned
#[used]
static mut READY_TASKS: *mut Vec<u32> = 0 as *mut _;
///contains id and address to where Pinned Future is in memory
#[used]
static mut NEXT_ID: *mut AtomicU32 = 0 as *mut _;

static mut FIRST_BEEPED: bool = false;

/// This function is called before the render function of the plugin
/// it's work is to make sure it triggers the update function
/// by setting a timer,
/// NOTE: User should not call it directly, unless they know
/// what they are doing
pub fn first_beep() {
    unsafe {
        if !FIRST_BEEPED {
            FIRST_BEEPED = true;
            set_timeout(0.01667); // 60fps
        }
    }
}

/// This function is called before the plugin's load
/// function is called, it does setup of the async runtime
/// and then subscribes to Timer and CustomMessage
/// (More might be added later)
/// NOTE: User should not call it directly, unless they know
/// what they are doing
pub fn init() {
    subscribe(&[EventType::Timer, EventType::CustomMessage]);
    INIT.call_once(|| unsafe {
        if TASKS as usize == 0 {
            let tasks = Box::new(Mutex::new(HashMap::default()));
            let ready_tasks = Box::new(Vec::default());
            let next_id = Box::new(AtomicU32::new(0));
            let reactors = Box::new(Mutex::new(HashMap::default()));
            REACTOR_NEXT_ID = Box::leak(Box::new(AtomicU32::new(0))) as *mut _;
            REACTOR_WAKES = Box::leak(reactors) as *mut _;
            NEXT_ID = Box::leak(next_id) as *mut _;
            TASKS = Box::leak(tasks) as *mut _;
            READY_TASKS = Box::leak(ready_tasks) as *mut _;
        }
    });
}

fn use_ready_tasks<'a, R, F: FnOnce(&mut Vec<u32>) -> R>(func: F) -> Option<R> {
    unsafe {
        if READY_TASKS as usize == 0 {
            eprintln!("Plugin wasn't created via zellij_runtime::register_async_plugin");
            None
        } else {
            Some(func((*READY_TASKS).as_mut()))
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
    fn on_message(&mut self, _message: String, _payload: String) {}
}

register_worker!(
    ZellijRuntimeWorker,
    zellij_runtime_worker,
    ZELLIJ_RUNTIME_WORKER
);

/// Registers plugin to use the async runtime, making it possible to
/// call spawn, and other functions of zellij_runtime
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
            zellij_runtime::init();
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

/// Wake the runtime, which handles runtime specific events
/// , get's called before  the plugin's update function
/// NOTE: Should never be called by user directly,
///  unless you know what you are doing
pub fn wake(event: Event) -> bool {
    match event {
        Event::CustomMessage(x, _y) => {
            // eprintln!("GOTTEN-> {x}- {y}");
            use_reactor_wakes(|mut reacts| {
                //go through all the values, get the one with timer type
                // and wake them
                let mut ids_to_remove = Vec::with_capacity(reacts.len());
                for (k, v) in reacts.iter() {
                    match v {
                        reactor::WakerTypes::Resumed(waker) => {
                            waker.wake_by_ref();
                            ids_to_remove.push(*k);
                        }
                        _ => {}
                    }
                }

                ids_to_remove.iter().for_each(|id| {
                    reacts.remove(id);
                });
            })
            .unwrap();

            //jump straight to render function without
            // polling futures
            if x == RENDER {
                unsafe { FIRST_BEEPED = false };
                return true;
            }
        }
        Event::Timer(_) => {
            use_reactor_wakes(|mut reacts| {
                //go through all the values, get the one with timer type
                // and wake them
                let mut ids_to_remove = Vec::with_capacity(reacts.len());
                for (k, v) in reacts.iter() {
                    match v {
                        reactor::WakerTypes::Timed(waker) => {
                            waker.wake_by_ref();
                            ids_to_remove.push(*k);
                        }
                        _ => {}
                    }
                }

                ids_to_remove.iter().for_each(|id| {
                    reacts.remove(id);
                });
            })
            .unwrap();
        }
        _ => {}
    };

    {
        use_ready_tasks(|readys| {
            eprintln!("Y0000006666 ready:{}", readys.len());
            while let Some(id) = readys.pop() {
                if let Some(mut fut) = use_tasks(|mut tsks| {
                    // eprintln!("Y0000005555");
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

/// Returns a new unique id on every call
/// that can be used when calling spawn with
pub fn get_id() -> Option<u32> {
    unsafe {
        let id = (*NEXT_ID).load(Ordering::Acquire);
        (*NEXT_ID).fetch_add(1, Ordering::Release);
        Some(id)
    }
}

/// Spawn a new async activity.
/// If None is passed as @id parameter then it will be
/// spawned everytime the call comes as a unique async task.
/// If you want to only spawn it once, then give it a single id,
/// by calling the function zellij_runtime::prelude::get_id(),
/// which returns a unique id, and means that runtime will check if a task
/// with such an id exists or not, if it does then the task is added to the queue
/// else nothing happens, even if the _this_ get's called over and over with
/// the same @id value eg:
///
/// self.id = get_id();
///
/// spawn(self.id, async {
///       for i in 0..10 {
///           eprintln!("YO-{i}");
///           sleep(Duration::from_secs(5)).await;
///       }
///  });
///
///  remember to store the id from get_id() to some state, otherwise just calling get_id(),
///  and passing it directly will be the same as passing None, as you will be passing a new
///  id everytime.
pub fn spawn<F: Future<Output = ()> + 'static>(id: Option<u32>, future: F) {
    unsafe {
        let mut fut_opt: Option<Box<F>> = None;
        let mut id_opt: Option<u32> = None;
        if let Some(id) = id {
            if id > (*NEXT_ID).load(Ordering::Acquire) {
                panic!(
                    "You spawned with a wierd id for your task, get id's from zellij_runtime::get_id"
                );
            }
            if !use_tasks(|tsks| tsks.get(&id).is_some()).unwrap() {
                fut_opt = Some(Box::new(future));
                id_opt = Some(id);
            }
        } else {
            let id = get_id().unwrap();
            fut_opt = Some(Box::new(future));
            id_opt = Some(id);
        }

        if let Some(fut) = fut_opt {
            let id = id_opt.unwrap();
            use_tasks(|mut tsks| {
                assert_eq!(tsks.insert(id, fut).is_none(), true);
            })
            .unwrap();
            use_ready_tasks(|readys| readys.push(id)).unwrap();
            show_self(true);
            // eprintln!(
            //     "ADDED TASK, length: {}",
            //     use_ready_tasks(|readys| { readys.len() }).unwrap()
            // );
        }
        post_message_to_plugin(PluginMessage::new_to_plugin(WAKE, WAKE));
    };
}

pub struct JoinHandle<T> {
    val: Rc<RefCell<Option<T>>>,
}

impl<T> JoinHandle<T> {
    fn new() -> Self {
        Self {
            val: Rc::new(RefCell::default()),
        }
    }
}

impl<T: Clone> Future for JoinHandle<T> {
    type Output = T;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> std::task::Poll<Self::Output> {
        if self.val.borrow().is_none() {
            post_message_to_plugin(PluginMessage::new_to_plugin(WAKE, WAKE));
            let waker = cx.waker().clone();
            use_reactor_wakes(|mut reacts| {
                let id = get_reactor_id();
                reacts.insert(id, WakerTypes::Resumed(waker))
            })
            .unwrap();
            Poll::Pending
        } else {
            if let Some(refr) = self.val.borrow().as_ref() {
                let val: T = (*refr).clone();
                Poll::Ready(val)
            } else {
                unreachable!("Should never arrive here");
            }
        }
    }
}

/// Spawns an awaitable async task, the async function passed into it
/// must be Clonable be Syncable
pub fn spawn_in<T: Clone + Sync + 'static, F: Future<Output = T> + 'static>(
    future: F,
) -> Box<JoinHandle<T>> {
    let handle = Box::new(JoinHandle::<T>::new());
    spawn(get_id(), {
        let copy = handle.val.clone();
        async move {
            let result = future.await;
            copy.borrow_mut().replace(result);
        }
    });
    handle
}
