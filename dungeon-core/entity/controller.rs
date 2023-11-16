pub trait Controller: 'static {}

#[derive(Debug, Default)]
pub struct EnvController {}

impl Controller for EnvController {
    
}

#[derive(Debug)]
pub struct PlayerController {}

impl Controller for PlayerController {
    
}

#[derive(Debug, Default)]
pub struct AiController {}

impl Controller for AiController {
    
}
