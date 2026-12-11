use crate::vector::Vector3;
use crate::triangle::Face;

pub struct Mesh {
    pub verticies: Vec<Vector3>,
    pub faces: Vec<Face>,
    pub rotation: Vector3,
}

impl Mesh {
    pub fn new(verticies: Vec<Vector3>, faces: Vec<Face>) -> Mesh {
        Mesh {
            verticies: verticies,
            faces: faces,
            rotation: Vector3 { x: 0.0, y: 0.0, z: 0.0 },
        }
    }
    pub fn get_basic_cube() -> Mesh {
        let vecs = vec![
            Vector3::new(-1.0, -1.0, -1.0),
            Vector3::new(-1.0,  1.0, -1.0),
            Vector3::new( 1.0,  1.0, -1.0),
            Vector3::new( 1.0, -1.0, -1.0),
            Vector3::new( 1.0,  1.0,  1.0),
            Vector3::new( 1.0, -1.0,  1.0),
            Vector3::new(-1.0,  1.0,  1.0),
            Vector3::new(-1.0, -1.0,  1.0),
        ];

        let faces = vec![
            //front
            Face::new(1, 2, 3),
            Face::new(1, 3, 4),
            //right
            Face::new(4, 3, 5),
            Face::new(4, 5, 6),
            //back
            Face::new(6, 5, 7),
            Face::new(6, 7, 8),
            //left
            Face::new(8, 7, 2),
            Face::new(8, 2, 1),
            //top
            Face::new(2, 7, 5),
            Face::new(2, 5, 3),
            //bottom
            Face::new(2, 7, 5),
            Face::new(6, 1, 4),
        ];
       Self::new(vecs, faces)
    }
}