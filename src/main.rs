extern crate sdl2;
mod display;

use std::time::Duration;

use sdl2::keyboard::Keycode;
use sdl2::event::Event;
use sdl2::pixels::PixelFormatEnum;

use crate::display::Display;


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

fn update() -> () {
    ::std::thread::sleep(Duration::new(0, 1_000_000_000u32 / 60));
}

fn render(video: &mut Display) -> () {
    video.clear_color_buffer(0xFF000000);
    
    //do all our fancy rendering here:
    video.draw_grid(50, 0xFF0000FF);
    video.draw_triangle(100, 200, 50, 250, 500, 550,0xFFFF00FF);
}

fn main() -> Result<(), String>  {
    let mut display = Display::new("SDL Renderer", 800, 600)?;

    let texture_creator = display.texture_creator();
    let mut color_buffer_texture = texture_creator
        .create_texture_streaming(PixelFormatEnum::ARGB8888, display.width, display.height)
        .map_err(|e| e.to_string())?;

    let mut running: bool = true;
    while running {
        running = process_input(&mut display);
        render(&mut display);        
        display.render_color_buffer(&mut color_buffer_texture)?;
        update();

    }
    Ok(())
}



