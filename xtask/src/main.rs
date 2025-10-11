use std::{
    env::{self},
    io::{self, stdout},
    process::{Command, exit},
};

fn create_and_cmd(args: Vec<&str>) -> io::Result<()> {
    let mut cmd = Command::new(args[0]);

    match cmd.args(args[1..].iter()).stdout(stdout()).status() {
        Ok(x) => match x.success() {
            true => Ok(()),
            false => Err(io::Error::from_raw_os_error(-1)),
        },
        Err(e) => Err(e),
    }
}

fn run_plugin(plugin_name: &str) -> io::Result<()> {
    let dir = env::current_dir()?;
    create_and_cmd(vec![
        "zellij",
        "plugin",
        "-s",
        "-f",
        "--",
        &format!(
            "file:{}/target/wasm32-wasip1/debug/examples/{plugin_name}.wasm",
            dir.to_str().unwrap()
        ),
    ])
}

fn run_build_on_zellij_runtime() -> io::Result<()> {
    let dir = env::current_dir()?;
    env::set_current_dir("./zellij-runtime").expect("Error: Run from root of workspace");
    create_and_cmd(vec!["cargo", "build", "--examples"])?;
    env::set_current_dir(dir)?;
    Ok(())
}

fn build_and_run_async_count() -> io::Result<()> {
    run_build_on_zellij_runtime()?;
    run_plugin("async_count")?;
    Ok(())
}
fn build_and_run_count() -> io::Result<()> {
    run_build_on_zellij_runtime()?;
    run_plugin("count")?;
    Ok(())
}

fn show_docs() -> io::Result<()> {
    let dir = env::current_dir()?;
    env::set_current_dir("./zellij-runtime").expect("Error: Run from root of workspace");
    create_and_cmd(vec!["cargo", "doc", "--open"])?;
    env::set_current_dir(dir)?;
    Ok(())
}

fn show_list() {
    println!("Here are the current examples runnable via `cargo x [name]`:");
    println!("async_count => A rust async implementation of dual counters");
    println!("count => A normal implementaiton of a rust plugin counter");
}

fn main() {
    let args: Vec<String> = env::args().into_iter().collect();

    if args.len() != 2 {
        eprintln!("Need to pass an argument");
        exit(-1);
    }

    match args[1].as_str() {
        "async_count" => build_and_run_async_count().unwrap(),
        "count" => build_and_run_count().unwrap(),
        "docs" => show_docs().unwrap(),
        "--list" => show_list(),
        _ => {
            eprintln!("Not valid arg passed");
            exit(-1);
        }
    }
}
