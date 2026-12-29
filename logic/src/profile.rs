use bevy::{ecs::entity::MapEntities, prelude::*};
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

#[derive(Debug, Clone, Serialize, Deserialize, MapEntities)]
pub struct StartSolo {
    #[entities]
    pub me: Entity,
}

#[derive(Debug, Clone, Serialize, Deserialize, MapEntities)]
pub struct StartDoubles {
    #[entities]
    pub me: Entity,
    #[entities]
    pub opponent: Entity,
}

#[derive(Debug, Clone, Serialize, Deserialize, MapEntities)]
pub struct EndGame {
    #[entities]
    pub me: Entity,
}

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct SlotPlayer(#[entities] pub Entity);
