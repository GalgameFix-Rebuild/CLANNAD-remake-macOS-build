@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var picture_sampler: sampler;
struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) tint: vec4<f32>,
    @location(2) shape: f32,
    @location(3) local: vec2<f32>,
    @location(4) rounding: vec4<f32>,
    @location(5) overlay_tint: vec4<f32>,
};
@vertex fn vertex_main(@location(0) position: vec2<f32>, @location(1) uv: vec2<f32>, @location(2) tint: vec4<f32>, @location(3) shape:f32, @location(4) local:vec2<f32>, @location(5) rounding:vec4<f32>, @location(6) overlay_tint:vec4<f32>) -> VertexOut {
    var out: VertexOut;
    out.position=vec4<f32>(position,0.0,1.0);
    out.uv=uv;
    out.tint=tint;
    out.shape=shape;
    out.local=local;
    out.rounding=rounding;
    out.overlay_tint=overlay_tint;
    return out;
}
@fragment fn fragment_main(in:VertexOut) -> @location(0) vec4<f32> {
    var color=textureSample(picture,picture_sampler,in.uv)*in.tint;
    // Fade the finished surface, not its artwork and veil independently. Otherwise
    // the thinning veil exposes a saturated copy of the scene halfway through a fade.
    color=vec4<f32>(mix(color.rgb,in.overlay_tint.rgb,in.overlay_tint.a),color.a);
    if(in.rounding.z > 0.0){
        let p=(in.local-vec2<f32>(0.5))*in.rounding.xy;
        let radius=select(3.0,in.rounding.z,p.x>0.0 && p.y>0.0);
        let q=abs(p)-in.rounding.xy*0.5+vec2<f32>(radius);
        let distance=length(max(q,vec2<f32>(0.0)))+min(max(q.x,q.y),0.0)-radius;
        color.a*=1.0-smoothstep(-0.7,0.7,distance);
        if(in.rounding.w>0.0){color.a*=smoothstep(-in.rounding.w-0.7,-in.rounding.w+0.7,distance);}
    }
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
