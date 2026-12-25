use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, States)]
pub enum ClientState {
    #[default]
    Title,
    Options,
    InGame,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, SubStates)]
#[source(ClientState = ClientState::InGame)]
pub enum NetworkState {
    #[default]
    Singleplayer,
    Multiplayer,
}
