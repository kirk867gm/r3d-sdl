
#[derive(Debug, Copy, Clone)]
pub struct Vector2 {
    pub x: f32,
    pub y: f32,
}


impl Vector2 {
    pub fn new(x: f32, y: f32) -> Vector2 {
        Self {
            x, y
        }
    }
}

#[derive(Debug, Copy, Clone)]
pub struct Vector3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vector3 {
    pub fn new(x: f32, y: f32, z: f32) -> Vector3 {
        Self {
            x: x,
            y: y,
            z: z,
        }
    }
    pub fn from_vertex3(v: Vector3) -> Vector3 {
        Self::new(v.x, v.y, v.z)
    }
    pub fn rotate_x(self, angle: f32) -> Vector3 {
        let cos: f32 = angle.cos();
        let sin: f32 = angle.sin();
        Vector3::new(
            self.x, 
            self.y * cos - self.z * sin,
            self.y * sin + self.z * cos)
    }

    pub fn rotate_y(self, angle: f32) -> Vector3 {
        let cos: f32 = angle.cos();
        let sin: f32 = angle.sin();
        Vector3::new(
            self.x * cos - self.z * sin, 
            self.y,
            self.x * sin + self.z * cos)
    }

    pub fn rotate_z(self, angle: f32) -> Vector3 {
        let cos: f32 = angle.cos();
        let sin: f32 = angle.sin();
        Vector3::new(
            self.x * cos - self.y * sin, 
            self.x * sin + self.y * cos,
            self.z)
    }

}