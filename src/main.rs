extern crate sdl2;
mod display;
mod vector; 
mod mesh;
mod triangle;

use triangle::Triangle; 
use std::time::Duration;

use sdl2::keyboard::Keycode;
use sdl2::event::Event;
use sdl2::pixels::PixelFormatEnum;

use crate::display::Display;
use crate::mesh::Mesh;
use crate::vector::{Vector2, Vector3};

#[allow(unused)]
fn setup() -> () {

}

fn process_input(d: &mut Display) -> bool  {
    for event in d.event_pump.poll_iter() {
            match event {
                Event::Quit { .. } |
                Event::KeyDown { keycode: Some(Keycode::Escape), .. } => {
                    return false;
                },
                _ => {}
            }
        }
    return true;
}

fn update(mesh: &mut Mesh, triangles_to_render: &mut Vec<Triangle>) -> () {
    
    //mesh.rotation.y += 0.01; 
    mesh.rotation.x += 0.01;

    let fov_factor = 640.0; 

    triangles_to_render.clear();

    let mut projected_triangle = Triangle::empty_triangle(); 

    for mesh_face in mesh.faces.iter() {
        let face_verticies: [Vector3; 3] = [
            Vector3::from_vertex3(mesh.verticies[(mesh_face.a - 1) as usize]),
            Vector3::from_vertex3(mesh.verticies[(mesh_face.b - 1) as usize]),
            Vector3::from_vertex3(mesh.verticies[(mesh_face.c - 1) as usize]),
        ];
        let mut i: usize = 0;
        for mut transformed_vertex in face_verticies {
            transformed_vertex = transformed_vertex.rotate_x(mesh.rotation.x);
            transformed_vertex = transformed_vertex.rotate_y(mesh.rotation.y);
            transformed_vertex = transformed_vertex.rotate_z(mesh.rotation.z);

            transformed_vertex.z -= 5.0; 

            //project the vertex by the x and y value: 
            let mut projected_point = Vector2::new((fov_factor * transformed_vertex.x) / transformed_vertex.z , (fov_factor * transformed_vertex.y) / transformed_vertex.z);
            //TODO: use the screen sizes
            projected_point.x += 800.0 / 2.0;
            projected_point.y += 600.0 / 2.0;

            projected_triangle.points[i] = projected_point; 
            i += 1;
        }
        triangles_to_render.push(projected_triangle);

    }

    ::std::thread::sleep(Duration::new(0, 1_000_000_000u32 / 60));
}

fn render(video: &mut Display, triangles: &mut Vec<Triangle>) -> () {
    //do all our fancy rendering here:
    //video.draw_grid(50, 0xFF0000FF);
    for triangle in triangles {
        video.draw_triangle(
            triangle.points[0].x as u32,
            triangle.points[0].y as u32,
            triangle.points[1].x as u32,
            triangle.points[1].y as u32,
            triangle.points[2].x as u32,
            triangle.points[2].y as u32,
     0xFFFFFFFF);
    }

}

fn main() -> Result<(), String>  {
    let mut display = Display::new("SDL Renderer", 800, 600)?;

    let texture_creator = display.texture_creator();
    let mut color_buffer_texture = texture_creator
        .create_texture_streaming(PixelFormatEnum::ARGB8888, display.width, display.height)
        .map_err(|e| e.to_string())?;

    //let mut mesh = Mesh::get_basic_cube();
    let mut mesh = Mesh::load_obj_file("src/assets/f22.obj").map_err(|e| e.to_string())?;
    let mut triangles: Vec<Triangle> = Vec::new(); 

    let mut running: bool = true;
    while running {
        running = process_input(&mut display);
        update(&mut mesh, &mut triangles);
        render(&mut display, &mut triangles);        
        display.render_color_buffer(&mut color_buffer_texture)?;
        display.clear_color_buffer(0xFF000000);
    }
    Ok(())
}



