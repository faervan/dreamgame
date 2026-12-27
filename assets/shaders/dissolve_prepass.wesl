import bevy_pbr::prepass::io::VertexOutput;
import super::utils::gradient_noise::noise_3d;

@group(constants::MATERIAL_BIND_GROUP)
@binding(100)
var<uniform> translation: vec3f;

@group(constants::MATERIAL_BIND_GROUP)
@binding(101)
var<uniform> process: f32;

@fragment
fn fs_main(mesh: VertexOutput) {
	// Needs to stay in sync with dissolve.wesl
	let a = noise_3d(mesh.world_position.xyz - translation, vec3f(20), 12.34994);
	let alpha_cutoff = process;
	if (a + 0.7) / 2 < alpha_cutoff {
		discard;
	}
}
