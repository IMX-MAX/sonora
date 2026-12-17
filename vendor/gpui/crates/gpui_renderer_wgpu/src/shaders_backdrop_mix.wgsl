
// --- backdrops mixed in one blend --- //

// With dual-source blending a backdrop mixes into what it covers in one draw,
// `dst = src0 + dst * (1 - src1.a)`, colour and alpha alike, so the target rounds the mix once.
// `fs_backdrop_punch` followed by `fs_backdrop` rounded twice and left lines across a flat colour.
struct BackdropMix {
    @location(0) @blend_src(0) color: vec4<f32>,
    @location(0) @blend_src(1) amount: vec4<f32>,
}

@fragment
fn fs_backdrop_mix(input: BackdropVarying) -> BackdropMix {
    let backdrop = load_backdrop(input.backdrop_id);
    let position = input.position.xy;
    let lens = backdrop_lens(backdrop, position);
    let red = textureSample(t_sprite, s_sprite, (position + lens.shift * (1.0 - LENS_FRINGE)) / globals.viewport_size);
    let green = textureSample(t_sprite, s_sprite, (position + lens.shift) / globals.viewport_size);
    let blue = textureSample(t_sprite, s_sprite, (position + lens.shift * (1.0 + LENS_FRINGE)) / globals.viewport_size);
    let amount = backdrop_cover(backdrop, lens.distance);
    let sampled = vec4<f32>(red.r, green.g, blue.b, green.a);
    return BackdropMix(backdrop_lit(backdrop, lens, sampled) * amount, vec4<f32>(amount));
}

@fragment
fn fs_backdrop_soft_mix(input: SoftBackdropVarying) -> BackdropMix {
    let backdrop = load_backdrop(input.backdrop_id);
    let lens = backdrop_lens(backdrop, input.position.xy);
    let sampled = sample_bspline((input.position.xy + lens.shift) / input.shrink);
    let amount = backdrop_cover(backdrop, lens.distance);
    return BackdropMix(backdrop_lit(backdrop, lens, sampled) * amount, vec4<f32>(amount));
}
