# Zellij Runtime 
## A Project to create an async runtime

### Reason for existing
Currently writing zellij plugins doesn't have an async rust like way of doing
async, and we can't really use `tokio` directly, as it comes with alot of
uncompatible ways of running inside wasm plugins which use the `wasip1` currently
in zellij mostly compatibility issues with the reactor and how zellij plugins operate .

Also this project was an interesting endevour on implementing an async runtime from
scratch in rust, just to see if I could do it, especially for zellij plugin's which
isn't exactly doesn't have the normal flow of control as normal rust functions with a
main.

Most of the information I gained for writing Async runtimes comes from this [book](https://www.packtpub.com/en-us/product/asynchronous-programming-in-rust-9781805128137).

### Implementation 
The actual implementation and information is a crate located [here](./zellij-runtime)

### Info
This repo has examples of plugins that can be started by running:
```bash
cargo x [plugin_name]
```

`[plugin_name]` being anything from the list of plugins that can be shown by running:
```bash
cargo x --list
```

eg:
```bash
cargo x async_count
```

The code that belonds the the plugin examples is located here [here](./zellij-runtime/src/bin).
The plugins are in their respective names in that directory, eg: `async_count.rs` is for `async_count`

## Contributions
Contributions are welcome

## LICENSE
This project uses the MIT License.
