use server::{connections::Connections, server::Server};
use std::time::Duration;
use tokio::{net::TcpListener, time::interval};

#[tokio::main]
async fn main() {
    let addr = "127.0.0.1:8088";
    let listener = TcpListener::bind(&addr).await.expect("Can't listen");
    println!("Listening on {addr}");

    let mut server = Server::new();
    let mut connections = Connections::default();
    let mut ticks = interval(Duration::from_secs_f64(1.0 / 60.0));
    loop {
        tokio::select! {
            Ok((stream, _)) = listener.accept() => connections.accept(stream),
            _ = ticks.tick() => connections.tick(&mut server),
        }
    }
}
