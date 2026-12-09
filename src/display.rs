use sdl2::render::UpdateTextureError::PitchOverflows;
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

    pub fn draw_rect(&mut self, x: u32, y: u32, width: u32, height: u32, color: u32) {
        for i in 0..width {
            for j in 0..height {
                let current_x = x + i;
                let current_y = y + j;
                self.draw_pixel(current_x, current_y, color);
            }
        }
    }

}