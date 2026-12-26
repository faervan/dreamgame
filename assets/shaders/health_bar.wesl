import bevy_pbr::render::forward_io::VertexOutput;

@group(constants::MATERIAL_BIND_GROUP)
@binding(0)
var<uniform> health_fraction: f32;

@group(constants::MATERIAL_BIND_GROUP)
@binding(1)
var<uniform> predicted_fraction: f32;

@fragment
fn fs_main(mesh: VertexOutput) -> @location(0) vec4f {
	if mesh.uv.x >= health_fraction {
		return vec4(0., 0., 0., 1.);
	} else if mesh.uv.x >= predicted_fraction {
		return vec4(0.85, 0.6, 0.1, 1.);
	} else {
		return vec4(1., 0., 0., 1.);
	}
}
