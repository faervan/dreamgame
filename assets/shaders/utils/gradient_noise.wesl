import bevy_pbr::forward_io::VertexOutput;
import bevy_pbr::mesh_view_bindings::globals;
import bevy_render::maths::PI_2;

fn noise_2d(uv: vec2f, grid_size: vec2f, seed: f32) -> f32 {
	let px = uv.x * grid_size.x;
	let py = uv.y * grid_size.y;

	var fx = fract(px);
	var fy = fract(py);

	let x0 = floor(px);
	let x1 = x0 + 1.;
	let y0 = floor(py);
	let y1 = y0 + 1.;

	let center = uv * grid_size;
	let tl = gradient_2d(vec2(x0, y0), center, seed);
	let tr = gradient_2d(vec2(x1, y0), center, seed);
	let bl = gradient_2d(vec2(x0, y1), center, seed);
	let br = gradient_2d(vec2(x1, y1), center, seed);

	fx = fade(fx);
	fy = fade(fy);
	let top = mix(tl, tr, fx);
	let bottom = mix(bl, br, fx);

	return mix(top, bottom, fy);
}

fn noise_3d(uv: vec3f, grid_size: vec3f, seed: f32) -> f32 {
	let p = uv * grid_size;
	let f = fract(p);
	let p0 = floor(p);

	let x0 = p0.x;
	let x1 = p0.x + 1;
	let y0 = p0.y;
	let y1 = p0.y + 1;
	let z0 = p0.z;
	let z1 = p0.z + 1;

	let center = uv * grid_size;
	let tlf = gradient_3d(vec3(x0, y0, z0), center, seed);
	let tlb = gradient_3d(vec3(x0, y0, z1), center, seed);
	let trf = gradient_3d(vec3(x1, y0, z0), center, seed);
	let trb = gradient_3d(vec3(x1, y0, z1), center, seed);
	let blf = gradient_3d(vec3(x0, y1, z0), center, seed);
	let blb = gradient_3d(vec3(x0, y1, z1), center, seed);
	let brf = gradient_3d(vec3(x1, y1, z0), center, seed);
	let brb = gradient_3d(vec3(x1, y1, z1), center, seed);

	let fx = fade(f.x);
	let fy = fade(f.y);
	let fz = fade(f.z);

	let top_front = mix(tlf, trf, fx);
	let bottom_front = mix(blf, brf, fx);
	let top_back = mix(tlb, trb, fx);
	let bottom_back = mix(blb, brb, fx);

	let top = mix(top_front, top_back, fz);
	let bottom = mix(bottom_front, bottom_back, fz);

	return mix(top, bottom, fy);
}

// https://mrl.cs.nyu.edu/~perlin/noise/
fn fade(t: f32) -> f32 {
	return t * t * t * (t * (t * 6 - 15) + 10);
}

fn gradient_3d(corner: vec3f, center: vec3f, seed: f32) -> f32 {
	let random_direction = random_vec3(corner * seed);
	return dot(random_direction, corner - center);
}

fn gradient_2d(corner: vec2f, center: vec2f, seed: f32) -> f32 {
	let angle = hash2(corner * seed) * PI_2;
	let random_direction = rotate_vec2(vec2(0., 1.), angle);
	return dot(random_direction, corner - center);
}

fn random_vec3(seed: vec3f) -> vec3f {
	// Height of the sphere, marking a circle
	let y = 2 * hash3(seed) - 1;
	// Radius of the circle marked by y.
	let r = sqrt(1 - y * y);

	let theta = hash3(seed * vec3f(19.4782, 2714.52, -26.392)) * PI_2;

	return vec3(
		r * cos(theta),
		y,
		r * sin(theta),
	);
}

fn rotate_vec2(in: vec2f, angle: f32) -> vec2f {
	let s = sin(angle);
	let c = cos(angle);

	return vec2(
		in.x * c - in.y * s,
		in.x * s + in.y * c
	);
}

fn hash3(v: vec3f) -> f32 {
	return hash(dot(v, vec3(284.2291, 28.3591, 60249.2)));
}

fn hash2(v: vec2f) -> f32 {
	return hash(dot(v, vec2(5742.948, 198.43)));
}

fn hash(v: f32) -> f32 {
	return fract(sin(v) * 3821.492173);
}
