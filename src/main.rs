use egor::app::App;
use egor::input::KeyCode;
use egor::math::Vec2;
use egor::render::Color;

fn main() {
    let mut position = Vec2::new(0.0, 0.0);
    let camera_position = position.clone();

    App::new()
        .title("SwordFightsOnline")
        .run(move |gfx, input, timer| {
            let speed = 200.0 * timer.delta;
            
            if input.key_held(KeyCode::ArrowRight) {
                position.x += speed;
            }
            if input.key_held(KeyCode::ArrowLeft) {
                position.x -= speed;
            }
            if input.key_held(KeyCode::ArrowUp) {
                position.y -= speed;
            }
            if input.key_held(KeyCode::ArrowDown) {
                position.y += speed;
            }
            
            //gfx.camera().target(camera_position);
            
            gfx.clear(Color::BLACK);
            
            gfx.rect()
                .at(position)
                .size(Vec2::new(50.0, 50.0))
                .color(Color::WHITE);
        });
}
