@group(0) @binding(0) var source: texture_2d<f32>;
@group(0) @binding(1) var linear_sampler: sampler;
@group(0) @binding(2) var<uniform> direction: vec4<f32>;
@group(0) @binding(3) var original: texture_2d<f32>;
struct Out { @builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vertex_main(@builtin(vertex_index) i:u32) -> Out {
    let uv=vec2<f32>(f32((i<<1u)&2u),f32(i&2u));
    var out:Out;
    out.position=vec4<f32>(uv.x*2.0-1.0,1.0-uv.y*2.0,0.0,1.0);
    out.uv=uv;
    return out;
}
@fragment fn blur(in:Out) -> @location(0) vec4<f32> {
    let step=direction.xy;
    var color=textureSample(source,linear_sampler,in.uv)*0.227027027;
    color+=(textureSample(source,linear_sampler,in.uv+step*1.384615385)+textureSample(source,linear_sampler,in.uv-step*1.384615385))*0.316216216;
    color+=(textureSample(source,linear_sampler,in.uv+step*3.230769231)+textureSample(source,linear_sampler,in.uv-step*3.230769231))*0.070270270;
    return color;
}
@fragment fn copy(in:Out) -> @location(0) vec4<f32> {
    return mix(textureSample(original,linear_sampler,in.uv),textureSample(source,linear_sampler,in.uv),direction.w);
}
@fragment fn downsample(in:Out) -> @location(0) vec4<f32> {
    let texel=1.0/vec2<f32>(textureDimensions(source));
    return (
        textureSample(source,linear_sampler,in.uv+texel*vec2<f32>(-1.0,-1.0))+
        textureSample(source,linear_sampler,in.uv+texel*vec2<f32>(1.0,-1.0))+
        textureSample(source,linear_sampler,in.uv+texel*vec2<f32>(-1.0,1.0))+
        textureSample(source,linear_sampler,in.uv+texel*vec2<f32>(1.0,1.0))
    )*0.25;
}
