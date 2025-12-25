use crate::unit::Unit;
use godot::prelude::*;

pub enum CommandResult {
    Nothing,
    Done,
}

pub trait Command {
    fn process(&mut self, delta: f64, unit: &mut Unit) -> CommandResult;
}

pub struct MoveCommand {
    target: Vector2,
}

impl MoveCommand {
    pub fn new(target: Vector2) -> Self {
        Self { target: target }
    }
}

impl Command for MoveCommand {
    fn process(&mut self, delta: f64, unit: &mut Unit) -> CommandResult {
        let diff = self.target - unit.pos; 
        if (diff).length() < 0.1 {
            unit.is_moving = false;
            return CommandResult::Done
        }
        unit.is_moving = true;
        unit.direction = diff.angle();
        CommandResult::Nothing
    }
}
