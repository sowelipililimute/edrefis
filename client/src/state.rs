use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, States)]
pub enum ClientState {
    #[default]
    InitialLoading,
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

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, SubStates)]
#[source(ClientState = ClientState::InGame)]
pub enum PauseState {
    #[default]
    Running,
    Paused,
}
