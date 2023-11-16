use std::any::Any;

pub trait Component: Any {}

#[derive(Debug)]
pub struct DebugComponent {

}

impl Component for DebugComponent {
    
}

pub struct AttributeComponent {

}

impl Component for AttributeComponent {
    
}
