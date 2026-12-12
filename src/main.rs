pub struct Position {
    pub x: f32,
    pub y: f32
}

pub struct Charge {
    pub mass: f32,
    pub energy: f32,
    pub position: Position
}


fn main() {
    let mut charges: Vec<Charge> = vec![];

    charges.push(Charge { mass: 1.0, energy: 1.0, position: Position { x: 0.0, y: 0.0 } });
    charges.push(Charge { mass: 0.0, energy: 1.0, position: Position { x: 1.0, y: 1.0 } });
    
    println!("{:?} changes", charges.len());
}
