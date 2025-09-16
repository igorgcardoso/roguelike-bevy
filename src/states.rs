use bevy::prelude::*;

pub enum GameState {
    #[default]
    LoadAssets,
    InGame,
    GameOver,
}
