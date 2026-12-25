use std::{
    iter,
    mem::{self, MaybeUninit},
};

use bevy::{
    ecs::{
        bundle::DynamicBundle,
        component::{ComponentId, Components, ComponentsRegistrator, StorageType},
    },
    prelude::*,
    ptr::{MovingPtr, OwningPtr},
};

pub trait EffectFn: FnOnce(&mut EntityWorldMut) + Send + Sync + 'static {}

/// Runs an effect on an entity when inserted as a bundle
pub fn effect(f: impl EffectFn) -> impl Bundle {
    Effect(f)
}

impl<F> EffectFn for F where F: FnOnce(&mut EntityWorldMut) + Send + Sync + 'static {}

struct Effect<F: EffectFn>(F);

unsafe impl<F: EffectFn> Bundle for Effect<F> {
    fn component_ids(_: &mut ComponentsRegistrator) -> impl Iterator<Item = ComponentId> + use<F> {
        iter::empty()
    }

    fn get_component_ids(_: &Components) -> impl Iterator<Item = Option<ComponentId>> {
        iter::empty()
    }
}

impl<F: EffectFn> DynamicBundle for Effect<F> {
    type Effect = Self;

    unsafe fn get_components(
        ptr: MovingPtr<'_, Self>,
        _: &mut impl FnMut(StorageType, OwningPtr<'_>),
    ) {
        mem::forget(ptr);
    }

    unsafe fn apply_effect(ptr: MovingPtr<'_, MaybeUninit<Self>>, entity: &mut EntityWorldMut) {
        let Effect(f) = unsafe { ptr.assume_init() }.read();

        if entity.is_spawned() {
            f(entity);
        }
    }
}
