// SPDX-FileCopyrightText: 2024 Janet Blackquill <uhhadd@gmail.com>
//
// SPDX-License-Identifier: MPL-2.0

use bevy::{ecs::query::QueryFilter, prelude::*};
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
pub enum ActivePieceState {
    ActivePiece { piece: Piece },
    Delay { ticks_remaining: i32 },
}

impl ActivePieceState {
    pub fn piece(&self) -> Option<Piece> {
        match self {
            ActivePieceState::ActivePiece { piece } => Some(*piece),
            ActivePieceState::Delay { .. } => None,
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
pub enum GameState {
    Idle,
    ClearDelay {
        ticks_remaining: i32,
        rows_to_lower: Vec<i32>,
    },
    GameOver {
        ticks_remaining: i32,
    },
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
        GameState::Idle {},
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
        ActivePieceState::Delay {
            ticks_remaining: 120,
        },
        NextPiece(randomizer.next_piece(piece_spawn_x)),
        randomizer,
        InputState::default(),
        ActionState::<FrameInputs>::default(),
        FieldSlot { piece_spawn_x },
    )
}

pub fn field_system<F: QueryFilter>(
    q_field: Query<(&FieldSlots, &Field, &mut Well, &mut Level, &mut GameState), F>,
    mut q_field_slots: Query<(
        Entity,
        &mut ActivePieceState,
        &mut Randomizer,
        &mut InputState,
        &mut NextPiece,
        &FieldSlot,
        Option<&ActionState<FrameInputs>>,
    )>,
) {
    for (slots, field, mut well, mut level, mut well_state) in q_field {
        let mut pieces: Vec<(i32, Entity, Option<Piece>)> = q_field_slots
            .iter_many(&slots.0)
            .matched()
            .map(|(entity, state, _, _, _, slot, _)| (slot.piece_spawn_x, entity, state.piece()))
            .collect();
        pieces.sort_by_key(|(spawn_x, ..)| *spawn_x);

        if let GameState::GameOver {
            ref mut ticks_remaining,
        } = *well_state
        {
            *ticks_remaining -= 1;

            if *ticks_remaining == 0 {
                let mut iter = q_field_slots.iter_many_mut(&slots.0).matched();
                while let Some((_, mut piece_state, mut randomizer, _, mut next, field_slot, _)) =
                    iter.fetch_next()
                {
                    let mut new_randomizer = randomizer.restarted();
                    well.reset();
                    *next = NextPiece(new_randomizer.next_piece(field_slot.piece_spawn_x));
                    *piece_state = ActivePieceState::ActivePiece {
                        piece: new_randomizer.next_piece(field_slot.piece_spawn_x),
                    };
                    *randomizer = new_randomizer;
                    level.0 = 0;
                }
                *well_state = GameState::Idle {};
            }

            continue;
        };

        for i in 0..pieces.len() {
            let entity = pieces[i].1;
            let others: Vec<Piece> = pieces
                .iter()
                .filter(|(_, other, _)| *other != entity)
                .filter_map(|(_, _, piece)| *piece)
                .collect();
            let Ok((
                _,
                mut piece_state,
                mut randomizer,
                mut inputs,
                mut next,
                field_slot,
                Some(held),
            )) = q_field_slots.get_mut(entity)
            else {
                continue;
            };

            inputs.tick(held.0);

            if inputs.just_pressed(Input::DebugLevel) {
                level.0 += 50;
            }

            match *piece_state {
                ActivePieceState::ActivePiece { ref mut piece } => {
                    piece.do_sonic(&well, &others, &*inputs);
                    piece.do_rotate(&well, &others, &*inputs);
                    piece.do_horizontal(&well, &others, &*inputs);
                    piece.do_gravity(&well, &others, &*inputs, level_to_gravity(level.0), true);

                    if piece.should_lock(&well, &*inputs) {
                        piece.lock_to(&mut well);
                        // sounds.lock();
                        let cleared_rows = well.do_clear();
                        if cleared_rows.len() > 0 {
                            // sounds.line_clear();
                            level.0 += cleared_rows.len() as u32;

                            let rows_to_lower =
                                cleared_rows.iter().map(|x| x.0).collect::<Vec<i32>>();

                            if field.clear_delay > 0 {
                                *well_state = GameState::ClearDelay {
                                    ticks_remaining: field.clear_delay,
                                    rows_to_lower,
                                };
                            } else {
                                well.commit_clear(&rows_to_lower);
                            }

                            *piece_state = ActivePieceState::Delay {
                                ticks_remaining: field.clear_delay + field.place_delay,
                            };
                        } else {
                            *piece_state = ActivePieceState::Delay {
                                ticks_remaining: field.place_delay,
                            };
                        }
                    }
                }
                ActivePieceState::Delay {
                    ref mut ticks_remaining,
                } => {
                    *ticks_remaining -= 1;

                    if *ticks_remaining == 0 {
                        let mut target_rotation;
                        if inputs.pressed(Input::CW) || inputs.pressed(Input::CW2) {
                            target_rotation = next.0.rotation.cw();
                        } else if inputs.pressed(Input::CCW) || inputs.pressed(Input::CCW2) {
                            target_rotation = next.0.rotation.ccw();
                        } else {
                            target_rotation = next.0.rotation;
                        }

                        if next.0.blocked(&well, &others, 0, 0, target_rotation) {
                            target_rotation = next.0.rotation;
                        }

                        if next.0.collides_with(&well, 0, 0, target_rotation) {
                            *well_state = GameState::GameOver {
                                ticks_remaining: 60 * 5,
                            };
                            break;
                        } else if next.0.overlaps_with(&others, 0, 0, target_rotation) {
                            *ticks_remaining = 1;
                        } else {
                            if level.0 % 100 != 99 {
                                level.0 += 1;
                            }
                            next.0.rotation = target_rotation;
                            next.0.do_gravity(
                                &well,
                                &others,
                                &*inputs,
                                level_to_gravity(level.0),
                                false,
                            );
                            *piece_state = ActivePieceState::ActivePiece { piece: next.0 };
                            *next = NextPiece(randomizer.next_piece(field_slot.piece_spawn_x));
                            // sounds.block_spawn(next.color);
                        }
                    }
                }
            }

            pieces[i].2 = piece_state.piece();
        }

        match *well_state {
            GameState::Idle => {}
            GameState::ClearDelay {
                ref mut ticks_remaining,
                ref mut rows_to_lower,
            } => {
                *ticks_remaining -= 1;

                if *ticks_remaining == 0 {
                    well.commit_clear(rows_to_lower);
                    *well_state = GameState::Idle;
                }
            }
            GameState::GameOver { .. } => {}
        }
    }
}
