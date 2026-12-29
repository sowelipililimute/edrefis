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
pub enum SessionState {
    #[default]
    Local,
    Online,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, SubStates)]
#[source(ClientState = ClientState::InGame)]
pub enum PauseState {
    #[default]
    Running,
    Paused,
}
