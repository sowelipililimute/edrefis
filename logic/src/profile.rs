use bevy::prelude::*;
use serde::{Deserialize, Serialize};

pub struct ProfileChannel;

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub seat: SeatId,
    pub username: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, PartialOrd, Ord)]
pub struct SeatId(pub u8);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Join {
    pub seat: SeatId,
    pub username: String,
}

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct SlotPlayer(#[entities] pub Entity);
