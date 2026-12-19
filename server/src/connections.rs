use std::collections::HashMap;

use futures_util::{SinkExt, StreamExt};
use logic::proto::{ClientToServer, ServerToClient};
use nanoserde::{DeJson, SerJson};
use tokio::{
    io::{AsyncRead, AsyncWrite},
    sync::mpsc::{self, error::TryRecvError},
};
use tokio_tungstenite::{accept_async, tungstenite::Message};

use crate::server::{Server, ServerPeer};

const QUEUE_SIZE: usize = 128;

struct Connection {
    incoming: mpsc::Receiver<ClientToServer>,
    outgoing: mpsc::Sender<ServerToClient>,
    task: tokio::task::JoinHandle<()>,
}

impl Drop for Connection {
    fn drop(&mut self) {
        self.task.abort();
    }
}

#[derive(Default)]
pub struct Connections {
    next_id: u32,
    sockets: HashMap<u32, Connection>,
}

impl Connections {
    pub fn accept(&mut self, stream: impl AsyncRead + AsyncWrite + Unpin + Send + 'static) {
        let id = self.next_id;
        self.next_id += 1;
        let (tx, incoming) = mpsc::channel(QUEUE_SIZE);
        let (outgoing, mut rx) = mpsc::channel::<ServerToClient>(QUEUE_SIZE);
        let task = tokio::spawn(async move {
            let Ok(mut socket) = accept_async(stream).await else {
                return;
            };
            loop {
                tokio::select! {
                    message = socket.next() => match message {
                        Some(Ok(Message::Text(text))) => {
                            let Ok(packet) = ClientToServer::deserialize_json(&text) else {
                                break;
                            };
                            if tx.send(packet).await.is_err() {
                                break;
                            }
                        }
                        Some(Ok(Message::Ping(_) | Message::Pong(_))) => continue,
                        Some(Ok(Message::Close(_))) => {
                            let _ = socket.flush().await;
                            break;
                        }
                        _ => break,
                    },
                    packet = rx.recv() => {
                        let Some(packet) = packet else { break };
                        if socket.send(Message::Text(packet.serialize_json().into())).await.is_err() {
                            break;
                        }
                    }
                }
            }
        });
        self.sockets.insert(
            id,
            Connection {
                incoming,
                outgoing,
                task,
            },
        );
    }

    pub fn tick(&mut self, server: &mut Server) {
        self.sockets.retain(|&id, socket| {
            for _ in 0..QUEUE_SIZE {
                match socket.incoming.try_recv() {
                    Ok(packet) => server.queue_packet((id, packet)),
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        server.queue_disconnect(id);
                        return false;
                    }
                }
            }
            true
        });
        server.drain_events();
        server.tick();
        while let Some((id, packet)) = server.outgoing_packets.pop_front() {
            if let Some(socket) = self.sockets.get(&id) {
                if socket.outgoing.try_send(packet).is_err() {
                    self.sockets.remove(&id);
                    server.queue_disconnect(id);
                }
            }
        }
    }
}
