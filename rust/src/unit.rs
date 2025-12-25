use std::collections::VecDeque;

use godot::prelude::*;
use godot::classes::{INode3D, Node3D};

use crate::command::{Command, MoveCommand};
use crate::stats::{Stats};
use crate::types::{MetersPerSecond, Radian};

#[derive(GodotClass)]
#[class(init, base=Node3D)]
pub struct Unit {
    #[export]
    stats: OnEditor<Gd<Stats>>,

    //#[init(node = "Sprite")]
    //health_bar: OnReady<Gd<Sprite2D>>,

    base: Base<Node3D>,
    base_stats: Stats,
    pub direction: Radian,
    pub is_moving: bool,
    pub pos: Vector2,

    commands_queue: VecDeque<Box<dyn Command>>,
}



#[godot_api]
impl Unit {
    #[func]
    fn current_speed(&self) -> MetersPerSecond {
        self.base_stats.movement_speed
    }

    #[func]
    fn order_to_move(&mut self, target: Vector2) {
        self.commands_queue.clear();
        self.commands_queue.push_back(Box::new(MoveCommand::new(target)));
    }

    //self.signals().speed_increased().emit();
    #[signal]
    fn speed_increased();
}

#[godot_api]
impl INode3D for Unit {
    fn physics_process(&mut self, delta: f64) {
        if self.is_moving {
            self.pos += Vector2::from_angle(self.direction) * self.current_speed() * (delta as f32)
        }
        let new_3d_pos = Vector3 { x: self.pos.x, y: 0., z: self.pos.y };
        self.base_mut().set_position(new_3d_pos)
    }

    fn ready(&mut self) {
        let stats = (*self.stats.bind()).clone();
        self.base_stats = stats;
        self.stats.set_property(None)
    }

    fn process(&mut self, delta: f64) {
        let command = self.commands_queue.pop_back();
        if let Some(mut command) = command {
            let result = command.as_mut().process(delta, self);
            match result {
                crate::command::CommandResult::Done => {},
                crate::command::CommandResult::Nothing => {
                    self.commands_queue.push_back(command)
                }, 
            }
        }
    }
}
