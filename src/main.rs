mod skin;

use std::sync::Arc;
use std::time::Instant;

use gpui_kit::*;
use image::Frame;
use skin::{Canvas, RenderOptions, Texture};

const SKIN_PATH: &str = "assets/steve.png";
const CANVAS_SIZE: usize = 512;
const DISPLAY_SIZE: f32 = 400.0;

struct SkinProbe {
	yaw: f32,
	pitch: f32,
	canvas: Canvas,
	skin: Vec<u8>,
	skin_width: usize,
	skin_height: usize,
	image: Option<Arc<RenderImage>>,
	last_render_ms: f32,
	needs_render: bool,
	last_pos: Option<Point<Pixels>>,
	samples: Vec<f32>,
}

impl SkinProbe {
	fn new() -> Self {
		let img = image::open(SKIN_PATH)
			.unwrap_or_else(|e| panic!("无法读取 {SKIN_PATH}: {e}"))
			.to_rgba8();
		let (w, h) = img.dimensions();
		Self {
			yaw: 30.0,
			pitch: 15.0,
			canvas: Canvas::new(CANVAS_SIZE, CANVAS_SIZE),
			skin: img.into_raw(),
			skin_width: w as usize,
			skin_height: h as usize,
			image: None,
			last_render_ms: 0.0,
			needs_render: true,
			last_pos: None,
			samples: Vec::new(),
		}
	}

	fn render_skin(&mut self) {
		let start = Instant::now();
		let boxes = skin::build_player(false, self.skin_height < 64);
		let tex = Texture {
			data: &self.skin,
			width: self.skin_width,
			height: self.skin_height,
		};
		let opts = RenderOptions {
			yaw_deg: self.yaw,
			pitch_deg: self.pitch,
			..Default::default()
		};
		skin::render(&mut self.canvas, tex, &boxes, &opts);

		let buffer = image::RgbaImage::from_raw(
			self.canvas.width as u32,
			self.canvas.height as u32,
			{
				// GPUI 的 RenderImage 按 BGRA 解释字节；光栅器输出 RGBA，此处交换 R/B
				let mut pixels = self.canvas.rgba.clone();
				for px in pixels.chunks_exact_mut(4) {
					px.swap(0, 2);
				}
				pixels
			},
		)
		.expect("皮肤缓冲尺寸不匹配");
		let frame = Frame::new(buffer);
		self.image = Some(Arc::new(RenderImage::new(vec![frame])));
		self.last_render_ms = start.elapsed().as_secs_f32() * 1000.0;
	}
}

impl Render for SkinProbe {
	fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
		if self.needs_render {
			self.render_skin();
			self.samples.push(self.last_render_ms);
			self.needs_render = false;
		}

		let source = self
			.image
			.clone()
			.map(ImageSource::Render)
			.unwrap_or_else(|| ImageSource::from(""));

		div()
			.flex()
			.flex_col()
			.size_full()
			.bg(rgb(0x111318))
			.on_mouse_down(MouseButton::Left, cx.listener(|this, event: &MouseDownEvent, _, _| {
				this.last_pos = Some(event.position);
				this.samples.clear();
			}))
			.on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, _| {
				this.last_pos = None;
				let n = this.samples.len();
				if n > 0 {
					let sum: f32 = this.samples.iter().sum();
					let min = this.samples.iter().copied().fold(f32::INFINITY, f32::min);
					let max = this.samples.iter().copied().fold(0.0f32, f32::max);
					let report = format!("frames={n} avg={:.2}ms min={:.2}ms max={:.2}ms", sum / n as f32, min, max);
					println!("{report}");
					let _ = std::fs::write("drag-stats.txt", &report);
					this.samples.clear();
				}
			}))
			.on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
				if event.pressed_button != Some(MouseButton::Left) {
					this.last_pos = None;
					return;
				}
				let (dx, dy) = match this.last_pos {
					Some(prev) => (
						event.position.x.as_f32() - prev.x.as_f32(),
						event.position.y.as_f32() - prev.y.as_f32(),
					),
					None => (0.0, 0.0),
				};
				this.last_pos = Some(event.position);
				this.yaw += dx * 0.4;
				this.pitch = (this.pitch - dy * 0.4).clamp(-89.0, 89.0);
				this.needs_render = true;
				cx.notify();
			}))
			.child(
				div()
					.flex()
					.items_center()
					.justify_center()
					.flex_1()
					.child(
						img(source)
							.id("skin")
							.w(px(DISPLAY_SIZE))
							.h(px(DISPLAY_SIZE)),
					),
			)
			.child(
				div()
					.flex()
					.gap_4()
					.p_3()
					.text_sm()
					.text_color(rgb(0xc8ccd4))
					.child(format!("yaw {:.0}°  pitch {:.0}°", self.yaw, self.pitch))
					.child(format!("render {:.2} ms", self.last_render_ms))
					.child("拖动旋转"),
			)
	}
}

fn main() {
	application()
		.with_assets(assets::Assets)
		.run(|cx| {
			init(cx);
			let options = WindowOptions {
				window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
					None,
					size(px(560.0), px(600.0)),
					cx,
				))),
				..Default::default()
			};
			open_window(options, cx, |_, cx| cx.new(|_| SkinProbe::new()))
				.expect("Failed to open window");
		});
}
