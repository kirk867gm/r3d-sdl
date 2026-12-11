use sdl2::video::{Window, WindowContext};
use sdl2::render::{Canvas, TextureCreator, Texture};
use sdl2::EventPump;


pub struct Display {
    pub width: u32,
    pub height: u32,
    pub color_buffer: Vec<u32>,
    canvas: Canvas<Window>,
    pub event_pump: EventPump, 
    _sdl_context: sdl2::Sdl,
}

impl Display {
    pub fn new(title: &str, width: u32, height: u32) -> Result<Self, String> {
        let sdl_context = sdl2::init()?;
        let video = sdl_context.video()?;

        let window = video
                .window(title, width, height)
                .position_centered()
                .build()
                .map_err(|e| e.to_string())?;
        
        let canvas = window
            .into_canvas()
            .present_vsync()
            .build()
            .map_err(|e| e.to_string())?;

        let event_pump = sdl_context.event_pump()?;
        let color_buffer = vec![0; (width * height) as usize];

        Ok(Self {
            width,
            height,
            color_buffer,
            canvas,
            event_pump,
            _sdl_context: sdl_context,
        })

    }

    pub fn clear_color_buffer(&mut self, color: u32) {
        self.color_buffer.fill(color);
    }

    pub fn texture_creator(&self) -> TextureCreator<WindowContext> {
        self.canvas.texture_creator()
    }

    pub fn render_color_buffer(&mut self, texture: &mut Texture) -> Result<(), String> {
        //use bytemuck to safely cast &[u32] to &[u8]
        let byte_slice: &[u8] = bytemuck::cast_slice(&self.color_buffer);

        let pitch = (self.width as usize) * std::mem::size_of::<u32>();
        texture
            .update(None, byte_slice, pitch)
            .map_err(|e| e.to_string())?;

        self.canvas.copy(texture, None, None)?;
        self.canvas.present();
        Ok(())
    }

    pub fn draw_pixel(&mut self, x: u32, y: u32, color: u32) {
        self.color_buffer[((self.width * y) + x) as usize] = color;
    }

    #[allow(unused)]
    pub fn draw_rect(&mut self, x: u32, y: u32, width: u32, height: u32, color: u32) {
        for i in 0..width {
            for j in 0..height {
                let current_x = x + i;
                let current_y = y + j;
                self.draw_pixel(current_x, current_y, color);
            }
        }
    }

    #[allow(unused)]
    pub fn draw_grid(&mut self, grid_size: u32, color: u32) {
        for x in 0..self.width {
            for y in 0..self.height {
                if x % grid_size == 0 || y % grid_size == 0 {
                    self.draw_pixel(x, y, color);
                }
            }
        }
    }

    pub fn draw_line(&mut self, x0: u32, y0: u32, x1: u32, y1: u32, color: u32) {
        let delta_x: i32 = x1 as i32 - x0 as i32;
        let delta_y: i32 = y1 as i32 - y0 as i32;

        let longest_side_length = if delta_x.abs() > delta_y.abs() { delta_x.abs() } else { delta_y.abs() };

        let x_inc: f32 = delta_x as f32 / longest_side_length as f32;
        let y_inc: f32 = delta_y as f32 / longest_side_length as f32;

        let mut current_x: f32 = x0 as f32;
        let mut current_y: f32 = y0 as f32;

        for _ in 0..=longest_side_length {
            self.draw_pixel(current_x.round() as u32, current_y.round() as u32, color);
            current_x += x_inc; 
            current_y += y_inc;
        }
    }

    pub fn draw_triangle(&mut self, x0: u32, y0: u32, x1: u32, y1: u32, x2: u32, y2: u32, color: u32) {
        self.draw_line(x0, y0, x1, y1, color);
        self.draw_line(x1, y1, x2, y2, color);
        self.draw_line(x2, y2, x0, y0, color);
    }

}