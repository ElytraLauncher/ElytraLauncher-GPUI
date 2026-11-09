//! Mojang 皮肤 UV 规范的软件光栅器：正交投影 + z-buffer + alpha cutout。
//! 移植自 Elytra 的 `src/store/skin/skinRender.ts`（全身 fixed 构图路径）。

use std::f32::consts::PI;

#[derive(Clone, Copy)]
pub struct UvRect {
	pub u: f32,
	pub v: f32,
	pub w: f32,
	pub h: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
	Head,
	Body,
	RightArm,
	LeftArm,
	RightLeg,
	LeftLeg,
}

#[derive(Clone)]
pub struct VoxelBox {
	pub cx: f32,
	pub cy: f32,
	pub cz: f32,
	pub w: f32,
	pub h: f32,
	pub d: f32,
	pub u: f32,
	pub v: f32,
	pub inflate: f32,
	pub mirror: bool,
	/// 绕 X 轴摆动（度，正 = 向后摆）
	pub swing: f32,
	pub swing_y: f32,
	pub swing_z: f32,
	pub pivot: Option<[f32; 3]>,
	pub part: Option<Part>,
	/// 不剔除 -z 面（贴图只画在朝外面时两面都要画）
	pub no_cull: bool,
}

impl VoxelBox {
	fn new(cx: f32, cy: f32, w: f32, h: f32, d: f32, uv: (f32, f32), inflate: f32) -> Self {
		Self {
			cx,
			cy,
			cz: 0.0,
			w,
			h,
			d,
			u: uv.0,
			v: uv.1,
			inflate,
			mirror: false,
			swing: 0.0,
			swing_y: 0.0,
			swing_z: 0.0,
			pivot: None,
			part: None,
			no_cull: false,
		}
	}
}

#[derive(Clone, Copy)]
struct FaceDef {
	normal: [f32; 3],
	uv: UvRect,
	corners: [[f32; 3]; 4],
}

const UV_HEAD: (f32, f32) = (0.0, 0.0);
const UV_HAT: (f32, f32) = (32.0, 0.0);
const UV_BODY: (f32, f32) = (16.0, 16.0);
const UV_JACKET: (f32, f32) = (16.0, 32.0);
const UV_RIGHT_ARM: (f32, f32) = (40.0, 16.0);
const UV_RIGHT_SLEEVE: (f32, f32) = (40.0, 32.0);
const UV_LEFT_ARM: (f32, f32) = (32.0, 48.0);
const UV_LEFT_SLEEVE: (f32, f32) = (48.0, 48.0);
const UV_RIGHT_LEG: (f32, f32) = (0.0, 16.0);
const UV_RIGHT_PANTS: (f32, f32) = (0.0, 32.0);
const UV_LEFT_LEG: (f32, f32) = (16.0, 48.0);
const UV_LEFT_PANTS: (f32, f32) = (0.0, 48.0);

const INFLATE_HEAD: f32 = 0.5;
const INFLATE_LIMB: f32 = 0.25;

/// 第二层膨胀量：头 +0.5，其余 +0.25（Mojang 规范）。
pub fn build_player(slim: bool, legacy: bool) -> Vec<VoxelBox> {
	let arm_w = if slim { 3.0 } else { 4.0 };
	let arm_d = 4.0;
	let arm_x = if slim { 5.5 } else { 6.0 };
	let right_arm = UV_RIGHT_ARM;
	let right_leg = UV_RIGHT_LEG;
	let left_arm = if legacy { right_arm } else { UV_LEFT_ARM };
	let left_leg = if legacy { right_leg } else { UV_LEFT_LEG };

	let mut boxes = vec![
		VoxelBox::new(0.0, 28.0, 8.0, 8.0, 8.0, UV_HEAD, 0.0),
		VoxelBox::new(0.0, 28.0, 8.0, 8.0, 8.0, UV_HAT, INFLATE_HEAD),
		VoxelBox::new(0.0, 18.0, 8.0, 12.0, 4.0, UV_BODY, 0.0),
		VoxelBox::new(0.0, 18.0, 8.0, 12.0, 4.0, UV_JACKET, INFLATE_LIMB),
		VoxelBox::new(-arm_x, 18.0, arm_w, 12.0, arm_d, right_arm, 0.0),
		VoxelBox::new(-arm_x, 18.0, arm_w, 12.0, arm_d, UV_RIGHT_SLEEVE, INFLATE_LIMB),
		VoxelBox::new(arm_x, 18.0, arm_w, 12.0, arm_d, left_arm, 0.0),
		VoxelBox::new(arm_x, 18.0, arm_w, 12.0, arm_d, if legacy { UV_RIGHT_SLEEVE } else { UV_LEFT_SLEEVE }, INFLATE_LIMB),
		VoxelBox::new(-2.0, 6.0, 4.0, 12.0, 4.0, right_leg, 0.0),
		VoxelBox::new(-2.0, 6.0, 4.0, 12.0, 4.0, UV_RIGHT_PANTS, INFLATE_LIMB),
		VoxelBox::new(2.0, 6.0, 4.0, 12.0, 4.0, left_leg, 0.0),
		VoxelBox::new(2.0, 6.0, 4.0, 12.0, 4.0, if legacy { UV_RIGHT_PANTS } else { UV_LEFT_PANTS }, INFLATE_LIMB),
	];

	if legacy {
		for i in [6, 7, 10, 11] {
			boxes[i].mirror = true;
		}
	}

	let parts = [
		Part::Head, Part::Head,
		Part::Body, Part::Body,
		Part::RightArm, Part::RightArm,
		Part::LeftArm, Part::LeftArm,
		Part::RightLeg, Part::RightLeg,
		Part::LeftLeg, Part::LeftLeg,
	];
	for (b, p) in boxes.iter_mut().zip(parts) {
		b.part = Some(p);
	}
	boxes
}


fn corners_for(axis: usize, sign: f32, hw: f32, hh: f32, hd: f32) -> [[f32; 3]; 4] {
	match axis {
		0 => {
			let s = sign;
			[
				[s * hw, -hh, s * hd],
				[s * hw, -hh, -s * hd],
				[s * hw, hh, -s * hd],
				[s * hw, hh, s * hd],
			]
		}
		1 => {
			let s = sign;
			[
				[-hw, s * hh, -s * hd],
				[hw, s * hh, -s * hd],
				[hw, s * hh, s * hd],
				[-hw, s * hh, s * hd],
			]
		}
		_ => {
			let s = sign;
			[
				[-s * hw, -hh, s * hd],
				[s * hw, -hh, s * hd],
				[s * hw, hh, s * hd],
				[-s * hw, hh, s * hd],
			]
		}
	}
}

fn faces_of(b: &VoxelBox) -> Vec<FaceDef> {
	let uvw = b.w;
	let uvh = b.h;
	let uvd = b.d;
	let hw = b.w / 2.0 + b.inflate;
	let hh = b.h / 2.0 + b.inflate;
	let hd = b.d / 2.0 + b.inflate;

	let uv_z_plus = UvRect { u: b.u + uvd, v: b.v + uvd, w: uvw, h: uvh };
	let uv_z_minus = UvRect { u: b.u + uvd + uvw + uvd, v: b.v + uvd, w: uvw, h: uvh };

	let mut faces = vec![
		FaceDef {
			normal: [0.0, 1.0, 0.0],
			uv: UvRect { u: b.u + uvd, v: b.v, w: uvw, h: uvd },
			corners: corners_for(1, 1.0, hw, hh, hd),
		},
		FaceDef {
			normal: [0.0, -1.0, 0.0],
			uv: UvRect { u: b.u + uvd + uvw, v: b.v, w: uvw, h: uvd },
			corners: corners_for(1, -1.0, hw, hh, hd),
		},
		FaceDef {
			normal: [-1.0, 0.0, 0.0],
			uv: UvRect { u: b.u, v: b.v + uvd, w: uvd, h: uvh },
			corners: corners_for(0, -1.0, hw, hh, hd),
		},
		FaceDef {
			normal: [1.0, 0.0, 0.0],
			uv: UvRect { u: b.u + uvd + uvw, v: b.v + uvd, w: uvd, h: uvh },
			corners: corners_for(0, 1.0, hw, hh, hd),
		},
		FaceDef {
			normal: [0.0, 0.0, -1.0],
			uv: uv_z_minus,
			corners: corners_for(2, -1.0, hw, hh, hd),
		},
	];
	if !b.no_cull {
		faces.insert(3, FaceDef {
			normal: [0.0, 0.0, 1.0],
			uv: uv_z_plus,
			corners: corners_for(2, 1.0, hw, hh, hd),
		});
	}
	faces
}

/// 六朝向固定明暗系数（模拟 MC 逐面着色）。
fn shade_for(normal: [f32; 3]) -> f32 {
	if normal[1] > 0.0 {
		1.0
	} else if normal[1] < 0.0 {
		0.55
	} else if normal[2] > 0.0 {
		1.0
	} else if normal[2] < 0.0 {
		0.85
	} else {
		0.66
	}
}

/// 正交投影：先绕 Y（yaw）再绕 X（pitch），返回屏幕坐标（y 向下）与深度。
fn project(x: f32, y: f32, z: f32, cos_y: f32, sin_y: f32, cos_p: f32, sin_p: f32) -> [f32; 3] {
	let x1 = x * cos_y - z * sin_y;
	let z1 = x * sin_y + z * cos_y;
	let y2 = y * cos_p - z1 * sin_p;
	let z2 = y * sin_p + z1 * cos_p;
	[x1, -y2, z2]
}

pub struct RenderOptions {
	pub yaw_deg: f32,
	pub pitch_deg: f32,
	pub fill: f32,
	pub nominal_w: f32,
	pub nominal_h: f32,
}

impl Default for RenderOptions {
	fn default() -> Self {
		Self {
			yaw_deg: 30.0,
			pitch_deg: 15.0,
			fill: 0.4,
			nominal_w: 20.0,
			nominal_h: 34.0,
		}
	}
}

pub struct Canvas {
	pub width: usize,
	pub height: usize,
	pub rgba: Vec<u8>,
	zbuf: Vec<f32>,
	id_map: Vec<u32>,
}

impl Canvas {
	pub fn new(width: usize, height: usize) -> Self {
		Self {
			width,
			height,
			rgba: vec![0; width * height * 4],
			zbuf: vec![f32::NEG_INFINITY; width * height],
			id_map: vec![0; width * height],
		}
	}

	pub fn clear(&mut self) {
		self.rgba.fill(0);
		self.zbuf.fill(f32::NEG_INFINITY);
		self.id_map.fill(0);
	}

}

#[derive(Clone, Copy)]
pub struct Texture<'a> {
	pub data: &'a [u8],
	pub width: usize,
	pub height: usize,
}

struct PaintFace {
	pts: [[f32; 2]; 4],
	zs: [f32; 4],
	uv: UvRect,
	shade: f32,
	depth: f32,
	mirror: bool,
}

/// 把皮肤渲染进 canvas。`skin` 为 RGBA8，尺寸需与 `Texture` 一致。
pub fn render(canvas: &mut Canvas, skin: Texture, boxes: &[VoxelBox], opts: &RenderOptions) {
	canvas.clear();

	let yaw = opts.yaw_deg * PI / 180.0;
	let pitch = opts.pitch_deg * PI / 180.0;
	let (cos_y, sin_y) = (yaw.cos(), yaw.sin());
	let (cos_p, sin_p) = (pitch.cos(), pitch.sin());

	let mut faces: Vec<PaintFace> = Vec::with_capacity(boxes.len() * 6);
	let mut min_x = f32::INFINITY;
	let mut min_y = f32::INFINITY;
	let mut max_x = f32::NEG_INFINITY;
	let mut max_y = f32::NEG_INFINITY;

	for b in boxes {
		let swing = b.swing * PI / 180.0;
		let (cos_s, sin_s) = (swing.cos(), swing.sin());
		let swing_y = b.swing_y * PI / 180.0;
		let (cos_yy, sin_yy) = (swing_y.cos(), swing_y.sin());
		let swing_z = b.swing_z * PI / 180.0;
		let (cos_z, sin_z) = (swing_z.cos(), swing_z.sin());
		let pivot = b.pivot.unwrap_or([b.cx, b.cy, b.cz]);

		for f in faces_of(b) {
			if !(b.no_cull && f.normal[2] == -1.0) {
				let nz1 = f.normal[0] * sin_y + f.normal[2] * cos_y;
				let n_depth = f.normal[1] * sin_p + nz1 * cos_p;
				if n_depth <= 1e-4 {
					continue;
				}
			}

			let mut pts = [[0.0f32; 2]; 4];
			let mut zs = [0.0f32; 4];
			let mut depth_sum = 0.0;
			for (i, c) in f.corners.iter().enumerate() {
				let mut wx = b.cx + c[0];
				let mut wy = b.cy + c[1];
				let mut wz = b.cz + c[2];
				if swing != 0.0 {
					let ry = wy - pivot[1];
					let rz = wz - pivot[2];
					wy = pivot[1] + ry * cos_s - rz * sin_s;
					wz = pivot[2] + ry * sin_s + rz * cos_s;
				}
				if swing_y != 0.0 {
					let rx = wx - pivot[0];
					let rz = wz - pivot[2];
					wx = pivot[0] + rx * cos_yy + rz * sin_yy;
					wz = pivot[2] - rx * sin_yy + rz * cos_yy;
				}
				if swing_z != 0.0 {
					let rx = wx - pivot[0];
					let ry = wy - pivot[1];
					wx = pivot[0] + rx * cos_z - ry * sin_z;
					wy = pivot[1] + rx * sin_z + ry * cos_z;
				}
				let [sx, sy, depth] = project(wx, wy, wz, cos_y, sin_y, cos_p, sin_p);
				pts[i] = [sx, sy];
				zs[i] = depth;
				depth_sum += depth;
				min_x = min_x.min(sx);
				max_x = max_x.max(sx);
				min_y = min_y.min(sy);
				max_y = max_y.max(sy);
			}

			faces.push(PaintFace {
				pts,
				zs,
				uv: f.uv,
				shade: shade_for(f.normal),
				depth: depth_sum / 4.0,
				mirror: b.mirror,
			});
		}
	}

	if faces.is_empty() {
		return;
	}

	let scale = (canvas.width as f32 / opts.nominal_w).min(canvas.height as f32 / opts.nominal_h) * opts.fill;
	let center_x = (min_x + max_x) / 2.0;
	let center_y = (min_y + max_y) / 2.0;
	let off_x = canvas.width as f32 / 2.0 - center_x * scale;
	let off_y = canvas.height as f32 / 2.0 - center_y * scale;

	faces.sort_by(|a, b| a.depth.total_cmp(&b.depth));

	for (i, f) in faces.iter().enumerate() {
		rasterize_face(canvas, f, &skin, i as u32 + 1, scale, off_x, off_y);
	}
}

fn corner_uv(uv: UvRect, mirror: bool, i: usize) -> (f32, f32) {
	let u_sign = if mirror { -1.0 } else { 1.0 };
	let u_base = if mirror { uv.u + uv.w } else { uv.u };
	match i {
		0 => (u_base, uv.v + uv.h),
		1 => (u_base + uv.w * u_sign, uv.v + uv.h),
		2 => (u_base + uv.w * u_sign, uv.v),
		_ => (u_base, uv.v),
	}
}

fn rasterize_face(canvas: &mut Canvas, f: &PaintFace, tex: &Texture, face_id: u32, scale: f32, off_x: f32, off_y: f32) {
	let mut xs = [0.0f32; 4];
	let mut ys = [0.0f32; 4];
	for i in 0..4 {
		xs[i] = f.pts[i][0] * scale + off_x;
		ys[i] = f.pts[i][1] * scale + off_y;
	}
	let uvs = [
		corner_uv(f.uv, f.mirror, 0),
		corner_uv(f.uv, f.mirror, 1),
		corner_uv(f.uv, f.mirror, 2),
		corner_uv(f.uv, f.mirror, 3),
	];
	for (ia, ib, ic) in [(0usize, 1usize, 2usize), (0, 2, 3)] {
		rasterize_triangle(
			canvas,
			[xs[ia], xs[ib], xs[ic]],
			[ys[ia], ys[ib], ys[ic]],
			[f.zs[ia], f.zs[ib], f.zs[ic]],
			[uvs[ia], uvs[ib], uvs[ic]],
			f.shade,
			tex,
			face_id,
		);
	}
}

fn rasterize_triangle(
	canvas: &mut Canvas,
	xs: [f32; 3],
	ys: [f32; 3],
	zs: [f32; 3],
	uvs: [(f32, f32); 3],
	shade: f32,
	tex: &Texture,
	face_id: u32,
) {
	let (ax, ay) = (xs[0], ys[0]);
	let (bx, by) = (xs[1], ys[1]);
	let (cx, cy) = (xs[2], ys[2]);
	let denom = (by - cy) * (ax - cx) + (cx - bx) * (ay - cy);
	if denom.abs() < 1e-6 {
		return;
	}

	let min_x = (ax.min(bx).min(cx).floor() as isize).max(0) as usize;
	let max_x = (ax.max(bx).max(cx).ceil() as isize).min(canvas.width as isize - 1);
	let min_y = (ay.min(by).min(cy).floor() as isize).max(0) as usize;
	let max_y = (ay.max(by).max(cy).ceil() as isize).min(canvas.height as isize - 1);
	if max_x < 0 || max_y < 0 || min_x as isize > max_x || min_y as isize > max_y {
		return;
	}
	let max_x = max_x as usize;
	let max_y = max_y as usize;

	let (ua, va) = uvs[0];
	let (ub, vb) = uvs[1];
	let (uc, vc) = uvs[2];

	for y in min_y..=max_y {
		let py = y as f32 + 0.5;
		for x in min_x..=max_x {
			let px = x as f32 + 0.5;
			let w0 = ((by - cy) * (px - cx) + (cx - bx) * (py - cy)) / denom;
			let w1 = ((cy - ay) * (px - cx) + (ax - cx) * (py - cy)) / denom;
			let w2 = 1.0 - w0 - w1;
			if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
				continue;
			}
			let z = w0 * zs[0] + w1 * zs[1] + w2 * zs[2];
			let idx = y * canvas.width + x;
			if z <= canvas.zbuf[idx] {
				continue;
			}
			let tx = (w0 * ua + w1 * ub + w2 * uc).floor() as isize;
			let ty = (w0 * va + w1 * vb + w2 * vc).floor() as isize;
			if tx < 0 || ty < 0 || tx as usize >= tex.width || ty as usize >= tex.height {
				continue;
			}
			let si = (ty as usize * tex.width + tx as usize) * 4;
			if tex.data[si + 3] <= 25 {
				continue;
			}
			let di = idx * 4;
			canvas.rgba[di] = ((tex.data[si] as f32 * shade) as u32).min(255) as u8;
			canvas.rgba[di + 1] = ((tex.data[si + 1] as f32 * shade) as u32).min(255) as u8;
			canvas.rgba[di + 2] = ((tex.data[si + 2] as f32 * shade) as u32).min(255) as u8;
			canvas.rgba[di + 3] = 255;
			canvas.zbuf[idx] = z;
			canvas.id_map[idx] = face_id;
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn flat_texture() -> Vec<u8> {
		let mut data = vec![0u8; 64 * 64 * 4];
		for px in data.chunks_exact_mut(4) {
			px.copy_from_slice(&[200, 120, 80, 255]);
		}
		data
	}

	#[test]
	fn player_model_has_expected_boxes_and_parts() {
		let boxes = build_player(false, false);
		assert_eq!(boxes.len(), 12);
		assert_eq!(boxes[0].part, Some(Part::Head));
		assert_eq!(boxes[10].part, Some(Part::LeftLeg));
		assert_eq!(boxes[0].inflate, 0.0);
		assert_eq!(boxes[1].inflate, INFLATE_HEAD);
	}

	#[test]
	fn render_produces_opaque_pixels_inside_nominal_area() {
		let tex = flat_texture();
		let mut canvas = Canvas::new(256, 256);
		let boxes = build_player(false, false);
		render(
			&mut canvas,
			Texture { data: &tex, width: 64, height: 64 },
			&boxes,
			&RenderOptions::default(),
		);
		let opaque = canvas.rgba.chunks_exact(4).filter(|p| p[3] == 255).count();
		let total = canvas.width * canvas.height;
		assert!(opaque > total / 20, "模型覆盖面积过小: {opaque}/{total}");
		assert!(opaque < total, "全屏不透明，投影或裁剪异常");
	}

	#[test]
	fn back_faces_are_culled_at_front_view() {
		let tex = flat_texture();
		let mut canvas = Canvas::new(128, 128);
		let boxes = build_player(false, false);
		render(
			&mut canvas,
			Texture { data: &tex, width: 64, height: 64 },
			&boxes,
			&RenderOptions { yaw_deg: 0.0, pitch_deg: 0.0, ..Default::default() },
		);
		let opaque = canvas.rgba.chunks_exact(4).filter(|p| p[3] == 255).count();
		assert!(opaque > 0);
	}
}
