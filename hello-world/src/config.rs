use clap::Parser;
use std::net::SocketAddr;

/// Simple program to greet a person
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Args {
    /// Bind addr
    #[arg(long, env = "BIND_ADDR", default_value = "0.0.0.0:8080")]
    pub bind_addr: SocketAddr,

    /// Bind addr
    #[arg(long, env = "REGION", default_value = "default_region")]
    pub region: String,
}
