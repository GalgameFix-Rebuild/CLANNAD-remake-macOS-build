@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var picture_sampler: sampler;
struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) tint: vec4<f32>,
    @location(2) shape: f32,
};
@vertex fn vertex_main(@location(0) position: vec2<f32>, @location(1) uv: vec2<f32>, @location(2) tint: vec4<f32>, @location(3) shape:f32) -> VertexOut {
    var out: VertexOut;
    out.position=vec4<f32>(position,0.0,1.0);
    out.uv=uv;
    out.tint=tint;
    out.shape=shape;
    return out;
}
@fragment fn fragment_main(in:VertexOut) -> @location(0) vec4<f32> {
    var color=textureSample(picture,picture_sampler,in.uv)*in.tint;
    if(in.shape==11.0){return vec4<f32>(vec3<f32>(1.0)-color.rgb,color.a);}
    if(in.shape>=10.0){
        if(in.shape>19.0){color=vec4<f32>(tone_curve(color.rgb,u32(in.shape)),color.a);}
        else{
            let mono=dot(color.rgb,vec3<f32>(0.299,0.587,0.114));
            color=vec4<f32>(clamp(vec3<f32>(mono*0.78)+vec3<f32>(0.294,0.118,0.078),vec3<f32>(0.0),vec3<f32>(1.0)),color.a);
        }
        return color;
    }
    let r=length(in.uv*2.0-vec2<f32>(1.0));
    if(in.shape>1.5){let ring=(r-0.68)/0.12;color.a*=exp(-ring*ring)*(1.0-smoothstep(0.75,1.0,r));}
    else if(in.shape>0.5){color.a*=exp(-r*r*5.0)*(1.0-smoothstep(0.65,1.0,r));}
    return color;
}
