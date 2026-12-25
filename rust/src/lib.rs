//! «Попіл і Присяга»: увесь код гри. Godot малює, а думає Rust.
use godot::prelude::*;

mod util;
mod art;
mod faces;
mod hero;
mod inp;
mod snd;
mod ui;
mod views;
mod wheel;
mod terrain;
mod world;
mod city;
mod crypt;
mod snow;
mod player;
mod battle;
mod battle_hud;
mod screens;
mod hud;
mod story;
mod check;
mod game;
mod db;
mod g;
mod rt;

struct Popil;
#[gdextension]
unsafe impl ExtensionLibrary for Popil {}
