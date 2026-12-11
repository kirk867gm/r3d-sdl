
use crate::vector::Vector2; 

//A triangle face stored as its integer values
pub struct Face {
    pub a: u32,
    pub b: u32,
    pub c: u32,
}

impl Face {
    pub fn new(a: u32, b: u32, c: u32) -> Face {
        Face {
            a, b, c
        }
    }
    
}

#[derive(Debug, Copy, Clone)]
pub struct Triangle {
    pub points: [Vector2; 3]
}

impl Triangle {
    pub fn new(a: Vector2, b: Vector2, c: Vector2) -> Triangle {
        Triangle {
            points: [Vector2::from(a), Vector2::from(b), Vector2::from(c)]
        }
    }
    pub fn empty_triangle() -> Triangle {
        Triangle::new(
            Vector2::new(0.0, 0.0),
            Vector2::new(0.0, 0.0),
            Vector2::new(0.0, 0.0),
        )
    }
}