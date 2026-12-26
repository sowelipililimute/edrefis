use bevy::{ecs::entity::MapEntities, prelude::*};
use serde::{Deserialize, Serialize};

pub struct ProfileChannel;

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub username: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartSolo;

#[derive(Debug, Clone, Serialize, Deserialize, MapEntities)]
pub struct StartDoubles(#[entities] pub Entity);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EndGame;

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct SlotPlayer(#[entities] pub Entity);
