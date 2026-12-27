import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};
import bevy_pbr::render::mesh_functions;
import bevy_pbr::render::mesh_view_bindings::globals;
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing, alpha_discard};
import super::utils::gradient_noise::noise_3d;

@group(constants::MATERIAL_BIND_GROUP)
@binding(100)
var<uniform> translation: vec3f;

@group(constants::MATERIAL_BIND_GROUP)
@binding(101)
var<uniform> process: f32;

// see <https://bevy.org/examples/shaders/extended-material/>
@fragment
fn fs_main(mesh: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    // generate a PbrInput struct from the StandardMaterial bindings
    var pbr_input = pbr_input_from_standard_material(mesh, is_front);

	// Needs to stay in sync with dissolve_prepass.wesl
	var a = noise_3d(mesh.world_position.xyz - translation, vec3f(20), 12.34994);
	let alpha_cutoff = process;
	if (a + 0.7) / 2 < alpha_cutoff {
		discard;
	} else if (a + 0.7) / 2 < alpha_cutoff + 0.05 {
		return FragmentOutput (
			vec4f(0.8, 0.1, 0, 1)
		);
	}

    var out: FragmentOutput;
    // apply lighting
    out.color = apply_pbr_lighting(pbr_input);

    // apply in-shader post processing (fog, alpha-premultiply, and also tonemapping, debanding if the camera is non-hdr)
    // note this does not include fullscreen postprocessing effects like bloom.
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);

	return out;
}
