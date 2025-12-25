use crate::types::*;
use godot::prelude::*;

#[derive(GodotClass, Default, Clone)]
#[class(init, base=Resource)]
pub struct Stats {
    #[export_group(name = "Movement", prefix = "movement_")]
    #[export]
    pub movement_speed: MetersPerSecond
}
