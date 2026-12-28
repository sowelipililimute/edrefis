use bevy::prelude::*;
use std::marker::PhantomData;

/// Marker trait for components that are suitable for transient styles; i.e. hovering makes sense to change a button's background colour but not its size
pub trait TransientlyStylable: Component + Clone {}

impl TransientlyStylable for BorderColor {}
impl TransientlyStylable for BackgroundColor {}
impl TransientlyStylable for TextColor {}
impl TransientlyStylable for BoxShadow {}
impl TransientlyStylable for Outline {}
impl TransientlyStylable for BackgroundGradient {}

/// Component that holds a transient component for a given state, e.g. "hover background color"
#[derive(Component)]
pub struct Transient<State, T: TransientlyStylable>(pub T, PhantomData<State>);

/// Bundle of components that can turn into Transient<State>
pub trait TransientBundle<State> {
    fn into_transient(self) -> impl Bundle;
}

impl<State: Send + Sync + 'static, T: TransientlyStylable> TransientBundle<State> for T {
    fn into_transient(self) -> impl Bundle {
        Transient::<State, T>(self, PhantomData)
    }
}

macro_rules! transient_tuples {
    () => {};
    ($first:ident $(, $rest:ident)*) => {
        impl<State, $first: TransientBundle<State>, $($rest: TransientBundle<State>),*>
            TransientBundle<State> for ($first, $($rest,)*)
        {
            #[allow(non_snake_case)]
            fn into_transient(self) -> impl Bundle {
                let ($first, $($rest,)*) = self;
                ($first.into_transient(), $($rest.into_transient(),)*)
            }
        }

        transient_tuples!($($rest),*);
    };
}

transient_tuples!(A, B, C, D, E, F, G, H, I, J, K, L, M, N, O);

/// Tracking component for the base value of a component that can be transiently styled
#[derive(Component)]
pub struct Base<T: TransientlyStylable>(pub T);

/// A bundle of a component that can be transiently styled
#[derive(Bundle)]
pub struct Styled<T: TransientlyStylable> {
    value: T,
    base: Base<T>,
}

impl<T: TransientlyStylable> Styled<T> {
    pub fn new(value: T) -> Self {
        Self {
            base: Base(value.clone()),
            value,
        }
    }
}

impl<State, T> TransientBundle<State> for Styled<T>
where
    State: Send + Sync + 'static,
    T: TransientlyStylable,
{
    fn into_transient(self) -> impl Bundle {
        Transient::<State, T>(self.value, PhantomData)
    }
}

/// Transient state for hover styles
pub struct Hover;
/// Transient state for press styles
pub struct Press;
/// Transient state for focus styles
pub struct Focus;

/// Marker trait for bundles that can turn into transient bundles
pub trait Stateful:
    TransientBundle<Hover> + TransientBundle<Press> + TransientBundle<Focus>
{
}

impl<T: TransientlyStylable> Stateful for Styled<T> {}
