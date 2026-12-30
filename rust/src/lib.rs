//! «Попіл і Присяга»: увесь код гри. Godot малює, а думає Rust.
use godot::prelude::*;

mod util;
mod art;
mod faces;
mod grip;
mod moves;
mod trim;
mod hero;
mod inp;
mod jewel;
mod bones;
mod kit;
mod gossip;
mod dice;


mod snd;
mod amb;
mod ui;
mod views;
mod tree;
mod terrain;
mod wild;
mod forge;
mod growth;
mod monument;
mod world;
mod sky;
mod life;
mod night;
mod critters;
mod city;
mod crypt;
mod snow;
mod player;
mod battle;
mod fx;
mod bog;
mod sand;
mod keep;
mod pet;
mod far;
mod flora;
mod battle_hud;
mod screens;
mod hud;
mod story;
mod tale;
mod check;
mod game;
mod db;
mod g;
mod rt;
mod files;
mod deeds;
mod teach;
mod annals;
mod rig;
mod beast;
mod tack;
mod folk;

struct Popil;
#[gdextension]
unsafe impl ExtensionLibrary for Popil {}
