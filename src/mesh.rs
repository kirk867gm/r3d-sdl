use std::fs::File;
use std::io;
use std::fs;
use std::io::BufRead;
use std::io::BufReader;

use crate::vector;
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

    pub fn load_obj_file(filename: &str) -> io::Result<Mesh> {
        let file = File::open(filename).expect("Error Loading file");
        let reader = BufReader::new(file);

        let mut verts: Vec<Vector3> = Vec::new(); 
        let mut faces_local: Vec<Face> = Vec::new();
        for line in reader.lines() {
            let line = line.expect("Error parsing line");
            if line.starts_with("v ") {
                let vec_split: Vec<&str> = line.split_whitespace().collect();
                let vertex: Vector3 = Vector3::new(
                    vec_split[1].parse::<f32>().unwrap(), 
                    vec_split[2].parse::<f32>().unwrap(),
                    vec_split[3].parse::<f32>().unwrap());
                verts.push(vertex);
            }
            if line.starts_with("f ") {
                if let Some(face) = Mesh::parse_face(&line) {
                    faces_local.push(face);
                }
            }
        }

        Ok(Mesh::new(verts, faces_local))
    }

    fn parse_face(line: &str) -> Option<Face> {
        let mut face_split= line.split_whitespace().skip(1);
        let face_split_vert1 = face_split.next()?.split('/').next()?.parse::<u32>().ok()?;
        let face_split_vert2 = face_split.next()?.split('/').next()?.parse::<u32>().ok()?; 
        let face_split_vert3 = face_split.next()?.split('/').next()?.parse::<u32>().ok()?;
        Some(Face::new(face_split_vert1, face_split_vert2, face_split_vert3))
    }
}