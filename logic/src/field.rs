// SPDX-FileCopyrightText: 2024 Janet Blackquill <uhhadd@gmail.com>
//
// SPDX-License-Identifier: MPL-2.0

use bevy::{
    ecs::query::{QueryData, QueryFilter},
    prelude::*,
};
use lightyear::prelude::input::native::ActionState;
use serde::{Deserialize, Serialize};

use crate::{
    input::{FrameInputs, Input, InputState},
    piece::Piece,
    randomizer::Randomizer,
    well::Well,
};

#[derive(Component, Serialize, Deserialize)]
#[relationship(relationship_target = FieldSlots)]
pub struct FieldSlotOf(pub Entity);

#[derive(Component, Serialize, Deserialize)]
#[relationship_target(relationship = FieldSlotOf, linked_spawn)]
pub struct FieldSlots(Vec<Entity>);

#[derive(Copy, Clone, Eq, PartialEq, Hash, Component, Serialize, Deserialize, Debug)]
pub struct Level(pub u32);

#[derive(Debug, Clone, Component, Serialize, Deserialize, PartialEq, Eq)]
pub enum SlotState {
    ActivePiece { piece: Piece },
    Delay { ticks_remaining: i32 },
}

impl SlotState {
    pub fn piece(&self) -> Option<Piece> {
        match self {
            SlotState::ActivePiece { piece } => Some(*piece),
            SlotState::Delay { .. } => None,
        }
    }
}

#[derive(Debug, Clone, Component, Serialize, Deserialize, PartialEq, Eq)]
pub struct Field {
    clear_delay: i32,
    place_delay: i32,
}

#[derive(Debug, Clone, Component, Serialize, Deserialize, PartialEq, Eq)]
pub struct FieldSlot {
    pub piece_spawn_x: i32,
}

#[derive(Debug, Clone, Component, Serialize, Deserialize, PartialEq, Eq)]
pub struct NextPiece(pub Piece);

#[derive(Debug, Clone, Component, Serialize, Deserialize, PartialEq, Eq)]
pub enum FieldState {
    Playing,
    ClearDelay {
        ticks_remaining: i32,
        rows_to_lower: Vec<i32>,
    },
    GameOver {
        ticks_remaining: i32,
    },
}

#[derive(QueryData)]
#[query_data(mutable)]
pub struct FieldQuery {
    slots: &'static FieldSlots,
    config: &'static Field,
    well: &'static mut Well,
    level: &'static mut Level,
    state: &'static mut FieldState,
}

#[derive(QueryData)]
#[query_data(mutable)]
pub struct SlotQuery {
    entity: Entity,
    config: &'static FieldSlot,
    state: &'static mut SlotState,
    randomizer: &'static mut Randomizer,
    inputs: &'static mut InputState,
    next: &'static mut NextPiece,
    held: Option<&'static ActionState<FrameInputs>>,
}

pub fn level_to_gravity(level: u32) -> i32 {
    if level >= 500 {
        5120
    } else if level >= 450 {
        768
    } else if level >= 420 {
        1024
    } else if level >= 400 {
        1280
    } else if level >= 360 {
        1024
    } else if level >= 330 {
        768
    } else if level >= 300 {
        512
    } else if level >= 251 {
        256
    } else if level >= 247 {
        224
    } else if level >= 243 {
        192
    } else if level >= 239 {
        160
    } else if level >= 236 {
        128
    } else if level >= 233 {
        96
    } else if level >= 230 {
        64
    } else if level >= 220 {
        32
    } else if level >= 200 {
        4
    } else if level >= 170 {
        144
    } else if level >= 160 {
        128
    } else if level >= 140 {
        112
    } else if level >= 120 {
        96
    } else if level >= 100 {
        80
    } else if level >= 90 {
        64
    } else if level >= 80 {
        48
    } else if level >= 70 {
        32
    } else if level >= 60 {
        16
    } else if level >= 50 {
        12
    } else if level >= 40 {
        10
    } else if level >= 35 {
        8
    } else if level >= 30 {
        6
    } else {
        4
    }
}

pub fn field_bundle(
    cols: i32,
    rows: i32,
    hidden_rows: i32,
    clear_delay: i32,
    place_delay: i32,
) -> impl Bundle {
    (
        Well::new(cols as usize, rows as usize, hidden_rows as usize),
        Level(0u32),
        FieldState::Playing {},
        FieldSlots(vec![]),
        Field {
            clear_delay,
            place_delay,
        },
    )
}

pub fn field_slot_bundle(seed: u32, piece_spawn_x: i32) -> impl Bundle {
    let mut randomizer = Randomizer::new(seed);

    (
        SlotState::Delay {
            ticks_remaining: 120,
        },
        NextPiece(randomizer.next_piece(piece_spawn_x)),
        randomizer,
        InputState::default(),
        ActionState::<FrameInputs>::default(),
        FieldSlot { piece_spawn_x },
    )
}

fn ordered_slots(
    field: &FieldQueryItem,
    q_field_slots: &Query<SlotQuery>,
) -> Vec<(i32, Entity, Option<Piece>)> {
    let mut pieces: Vec<(i32, Entity, Option<Piece>)> = q_field_slots
        .iter_many(&field.slots.0)
        .matched()
        .map(|slot| (slot.config.piece_spawn_x, slot.entity, slot.state.piece()))
        .collect();
    pieces.sort_by_key(|(spawn_x, ..)| *spawn_x);
    pieces
}

fn other_pieces(ordered: &Vec<(i32, Entity, Option<Piece>)>, self_entity: Entity) -> Vec<Piece> {
    ordered
        .iter()
        .filter(|(_, other, _)| *other != self_entity)
        .filter_map(|(_, _, piece)| *piece)
        .collect()
}

fn tick_game_over(field: &mut FieldQueryItem, q_field_slots: &mut Query<SlotQuery>) -> bool {
    let FieldState::GameOver {
        ref mut ticks_remaining,
    } = *field.state
    else {
        return false;
    };

    *ticks_remaining -= 1;

    if *ticks_remaining == 0 {
        let mut iter = q_field_slots.iter_many_mut(&field.slots.0).matched();
        while let Some(mut slot) = iter.fetch_next() {
            let mut new_randomizer = slot.randomizer.restarted();
            field.well.reset();
            *slot.next = NextPiece(new_randomizer.next_piece(slot.config.piece_spawn_x));
            *slot.state = SlotState::ActivePiece {
                piece: new_randomizer.next_piece(slot.config.piece_spawn_x),
            };
            *slot.randomizer = new_randomizer;
            field.level.0 = 0;
        }
        *field.state = FieldState::Playing {};
    }

    true
}

fn tick_slot(
    field: &mut FieldQueryItem,
    slot: &mut SlotQueryItem,
    inputs: &ActionState<FrameInputs>,
    others: &[Piece],
) {
    slot.inputs.tick(inputs.0);

    if slot.inputs.just_pressed(Input::DebugLevel) {
        field.level.0 += 50;
    }

    match *slot.state {
        SlotState::ActivePiece { ref mut piece } => {
            piece.do_sonic(&field.well, &others, &*slot.inputs);
            piece.do_rotate(&field.well, &others, &*slot.inputs);
            piece.do_horizontal(&field.well, &others, &*slot.inputs);
            piece.do_gravity(
                &field.well,
                &others,
                &*slot.inputs,
                level_to_gravity(field.level.0),
                true,
            );

            if piece.should_lock(&field.well, &*slot.inputs) {
                piece.lock_to(&mut field.well);
                // sounds.lock();
                let cleared_rows = field.well.do_clear();
                if cleared_rows.len() > 0 {
                    // sounds.line_clear();
                    field.level.0 += cleared_rows.len() as u32;

                    let rows_to_lower = cleared_rows.iter().map(|x| x.0).collect::<Vec<i32>>();

                    if field.config.clear_delay > 0 {
                        *field.state = FieldState::ClearDelay {
                            ticks_remaining: field.config.clear_delay,
                            rows_to_lower,
                        };
                    } else {
                        field.well.commit_clear(&rows_to_lower);
                    }

                    *slot.state = SlotState::Delay {
                        ticks_remaining: field.config.clear_delay + field.config.place_delay,
                    };
                } else {
                    *slot.state = SlotState::Delay {
                        ticks_remaining: field.config.place_delay,
                    };
                }
            }
        }
        SlotState::Delay {
            ref mut ticks_remaining,
        } => {
            *ticks_remaining -= 1;

            if *ticks_remaining == 0 {
                let mut target_rotation;
                if slot.inputs.pressed(Input::CW) || slot.inputs.pressed(Input::CW2) {
                    target_rotation = slot.next.0.rotation.cw();
                } else if slot.inputs.pressed(Input::CCW) || slot.inputs.pressed(Input::CCW2) {
                    target_rotation = slot.next.0.rotation.ccw();
                } else {
                    target_rotation = slot.next.0.rotation;
                }

                if slot
                    .next
                    .0
                    .blocked(&field.well, &others, 0, 0, target_rotation)
                {
                    target_rotation = slot.next.0.rotation;
                }

                if slot
                    .next
                    .0
                    .collides_with(&field.well, 0, 0, target_rotation)
                {
                    *field.state = FieldState::GameOver {
                        ticks_remaining: 60 * 5,
                    };
                } else if slot.next.0.overlaps_with(&others, 0, 0, target_rotation) {
                    *ticks_remaining = 1;
                } else {
                    if field.level.0 % 100 != 99 {
                        field.level.0 += 1;
                    }
                    slot.next.0.rotation = target_rotation;
                    slot.next.0.do_gravity(
                        &field.well,
                        &others,
                        &*slot.inputs,
                        level_to_gravity(field.level.0),
                        false,
                    );
                    *slot.state = SlotState::ActivePiece { piece: slot.next.0 };
                    *slot.next = NextPiece(slot.randomizer.next_piece(slot.config.piece_spawn_x));
                    // sounds.block_spawn(next.color);
                }
            }
        }
    }
}

fn tick_clear_delay(field: &mut FieldQueryItem) {
    match *field.state {
        FieldState::Playing => {}
        FieldState::ClearDelay {
            ref mut ticks_remaining,
            ref mut rows_to_lower,
        } => {
            *ticks_remaining -= 1;

            if *ticks_remaining == 0 {
                field.well.commit_clear(rows_to_lower);
                *field.state = FieldState::Playing;
            }
        }
        FieldState::GameOver { .. } => {}
    }
}

pub fn field_system<F: QueryFilter>(
    mut q_field: Query<FieldQuery, F>,
    mut q_field_slots: Query<SlotQuery>,
) {
    for mut field in &mut q_field {
        if tick_game_over(&mut field, &mut q_field_slots) {
            continue;
        }

        let mut pieces = ordered_slots(&field, &q_field_slots);

        for i in 0..pieces.len() {
            let entity = pieces[i].1;
            let others = other_pieces(&pieces, entity);
            let Ok(mut slot) = q_field_slots.get_mut(entity) else {
                continue;
            };
            let Some(inputs) = slot.held else {
                continue;
            };

            tick_slot(&mut field, &mut slot, inputs, &others);

            if matches!(*field.state, FieldState::GameOver { .. }) {
                break;
            }

            pieces[i].2 = slot.state.piece();
        }

        tick_clear_delay(&mut field);
    }
}
