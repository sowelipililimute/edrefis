use bevy::{ecs::entity::MapEntities, prelude::*};
use serde::{Deserialize, Serialize};

pub struct RoomChannel;

#[derive(Component, Serialize, Deserialize)]
pub struct Room {
    pub name: String,
    pub player_capacity: u8,
    pub playing: u8,
    pub watching: u8,
}

#[derive(Component, Serialize, Deserialize)]
#[relationship(relationship_target = Members)]
#[component(immutable)]
pub struct MemberOf(pub Entity);

#[derive(Component)]
#[relationship_target(relationship = MemberOf)]
pub struct Members(Vec<Entity>);

#[derive(Component, Serialize, Deserialize)]
#[relationship(relationship_target = Players)]
#[component(immutable)]
pub struct PlayerOf(pub Entity);

#[derive(Component)]
#[relationship_target(relationship = PlayerOf)]
pub struct Players(Vec<Entity>);

#[derive(Component, Serialize, Deserialize)]
#[relationship(relationship_target = Watchers)]
#[component(immutable)]
pub struct WatcherOf(pub Entity);

#[derive(Component)]
#[relationship_target(relationship = WatcherOf)]
pub struct Watchers(Vec<Entity>);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateRoom {
    pub name: String,
    pub player_capacity: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize, MapEntities)]
pub struct JoinRoom {
    #[entities]
    pub room: Entity,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaveRoom;

#[derive(Debug, Clone, Serialize, Deserialize, MapEntities)]
pub struct ClaimSlot {
    #[entities]
    pub me: Entity,
}

#[derive(Debug, Clone, Serialize, Deserialize, MapEntities)]
pub struct ReleaseSlot {
    #[entities]
    pub me: Entity,
}

#[derive(Event, Debug, Clone, Serialize, Deserialize, MapEntities)]
pub enum StartGame {
    Solo {
        #[entities]
        me: Entity,
    },
    Doubles {
        #[entities]
        me: Entity,
        #[entities]
        opponent: Entity,
    },
}

impl StartGame {
    pub fn me(&self) -> Entity {
        match self {
            Self::Solo { me } => *me,
            Self::Doubles { me, .. } => *me,
        }
    }
}

#[derive(Event, Debug, Clone, Serialize, Deserialize, MapEntities)]
pub struct EndGame {
    #[entities]
    pub me: Entity,
}

pub struct GameSpec {
    pub cols: i32,
    pub clear_delay: i32,
    pub slots: Vec<SlotSpec>,
}

pub struct SlotSpec {
    pub player: Entity,
    pub spawn_x: i32,
    pub seed_offset: u32,
}

impl StartGame {
    pub fn spec(
        &self,
        room_of: impl Fn(Entity) -> Option<Entity>,
        busy: impl Fn(Entity) -> bool,
    ) -> Option<GameSpec> {
        let (cols, clear_delay, players) = match *self {
            Self::Solo { me } => (10, 41, vec![(me, 3)]),
            Self::Doubles { me, opponent } if me != opponent => {
                (14, 0, vec![(me, 3), (opponent, 10)])
            }
            Self::Doubles { .. } => return None,
        };
        let room = room_of(players[0].0)?;
        if players
            .iter()
            .any(|&(p, _)| busy(p) || room_of(p) != Some(room))
        {
            return None;
        }
        let slots = players
            .into_iter()
            .zip(0..)
            .map(|((player, spawn_x), seed_offset)| SlotSpec {
                player,
                spawn_x,
                seed_offset,
            })
            .collect();
        Some(GameSpec {
            cols,
            clear_delay,
            slots,
        })
    }
}
