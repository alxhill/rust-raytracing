#![allow(dead_code)]
extern crate image;

mod render;

use crate::render::canvas::CanvasTarget;
use crate::render::image::ImageTarget;
use crate::render::render_parallel;
use minifb::{Key, Window, WindowOptions};
use rust_raytracing::prelude::*;
use rust_raytracing::render::{render_serial, RenderContext};

fn main() {
    println!("Starting execution.");
    let scene = Scene::default_scene_one();

    let plane = ViewPlane::new(512, 512, 0.5);
    let mut camera = PinholeCamera::new(-100.0, 100.0);
    let mut sampler = MultiJittered::new(9);

    let flag = std::env::args().nth(1).unwrap_or("--display".to_string());

    match flag.as_str() {
        "--display" => {
            let mut buffer: Vec<u32> = vec![0; plane.width * plane.height];

            let mut window = Window::new(
                "Ray Tracer",
                plane.width,
                plane.height,
                WindowOptions::default(),
            )
            .expect("Unable to create window");

            window.set_target_fps(60);

            println!("Starting display.");
            while window.is_open() && !window.is_key_down(Key::Escape) {
                camera.position().move_by(&Vector3D::new(0.0, 0.0, 1.0));
                let ctx = RenderContext {
                    scene: &scene,
                    view_plane: &plane,
                    sampler: &mut sampler,
                    camera: &camera,
                };
                render_parallel(
                    &plane,
                    &ctx,
                    &mut CanvasTarget::new(&mut buffer, plane.width, plane.height),
                );
                window
                    .update_with_buffer(&buffer, plane.width, plane.height)
                    .expect("Unable to update window");
            }
        }
        "--output" => {
            let mut render: ImageTarget = plane.into();
            let ctx = RenderContext {
                scene: &scene,
                view_plane: &plane,
                sampler: &mut sampler,
                camera: &camera,
            };
            render_serial(&plane, &ctx, &mut render);
            render.save_image("output.png".to_string());
        }
        _ => println!("Invalid flag: {flag}"),
    }
}
