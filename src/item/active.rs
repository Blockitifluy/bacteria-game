//! A weapon equipped by an `controller`.
use crate::{
    controller::ControllerID,
    game::{GameContext, GameState},
    item::prelude::*,
};

/// A weapon equipped by an `controller`.
pub trait ActiveItem
where
    Self: 'static,
{
    /// Updated every frame
    fn on_update(&mut self, id: ControllerID, context: &GameContext, state: &mut GameState);

    /// Fired when the weapon is equipped
    fn on_equip(&mut self, context: &GameContext, state: &mut GameState);

    /// Gets the [`ItemDef`] of `Self`.
    fn get_def(&self) -> &'static ItemDef;

    /// Creates a new `self` from the provided `def`.
    /// # Parameters
    /// - `def`: the item definition
    /// # Returns
    /// A boxed `self`, if `def` has an invalid [`super::InnerDef`] then returns [`None`].
    fn new(def: &'static ItemDef) -> Option<Box<Self>>
    where
        Self: Sized;
}

/// An active item of [`super::InnerDef::None`].
///
/// Does nothing.
pub struct EmptyActive {
    pub(super) def: &'static ItemDef,
}

impl ActiveItem for EmptyActive {
    fn on_update(&mut self, _: ControllerID, _: &GameContext, _: &mut GameState) {}

    fn on_equip(&mut self, _: &GameContext, _: &mut GameState) {}

    fn get_def(&self) -> &'static ItemDef {
        self.def
    }
    fn new(def: &'static ItemDef) -> Option<Box<Self>> {
        Some(Box::new(Self { def }))
    }
}
