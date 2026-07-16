use std::env;

mod cli;
mod connection;
mod task;

fn main() {
    cli::run(env::args().collect());
}
