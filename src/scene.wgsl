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
// The guide follows the reference's original coordinates and proportions.
fn mouse_cubic_point(curve:mat4x2<f32>,t:f32) -> vec2<f32> {
    let u=1.0-t;
    return u*u*u*curve[0]+3.0*u*u*t*curve[1]+3.0*u*t*t*curve[2]+t*t*t*curve[3];
}
fn mouse_curve_distance(p:vec2<f32>,curve:mat4x2<f32>) -> vec2<f32> {
    var previous=curve[0];
    var nearest=1e10;
    var crossings=0.0;
    for(var step=1u;step<=16u;step=step+1u){
        let point=mouse_cubic_point(curve,f32(step)/16.0);
        let edge=point-previous;
        let v=p-previous;
        let offset=v-edge*clamp(dot(v,edge)/max(dot(edge,edge),0.0001),0.0,1.0);
        nearest=min(nearest,dot(offset,offset));
        if((previous.y>p.y)!=(point.y>p.y)){
            if(p.x<previous.x+(point.x-previous.x)*(p.y-previous.y)/(point.y-previous.y)){
                crossings=crossings+1.0;
            }
        }
        previous=point;
    }
    return vec2<f32>(nearest,crossings);
}
fn mouse_shell(uv:vec2<f32>,size:vec2<f32>,part:f32,selection_tint:vec4<f32>,stroke:f32) -> vec4<f32> {
    let p=vec2<f32>(131.0,187.0)+uv*vec2<f32>(149.0,218.0);
    var curves=array<mat4x2<f32>,6>(
        mat4x2<f32>(vec2<f32>(205.0,189.0),vec2<f32>(167.0,189.0),vec2<f32>(140.0,194.0),vec2<f32>(139.0,234.0)),
        mat4x2<f32>(vec2<f32>(139.0,234.0),vec2<f32>(138.0,263.0),vec2<f32>(129.0,297.0),vec2<f32>(135.0,336.0)),
        mat4x2<f32>(vec2<f32>(135.0,336.0),vec2<f32>(141.0,382.0),vec2<f32>(165.0,402.0),vec2<f32>(204.0,403.0)),
        mat4x2<f32>(vec2<f32>(204.0,403.0),vec2<f32>(244.0,404.0),vec2<f32>(268.0,381.0),vec2<f32>(275.0,337.0)),
        mat4x2<f32>(vec2<f32>(275.0,337.0),vec2<f32>(281.0,301.0),vec2<f32>(269.0,263.0),vec2<f32>(268.0,234.0)),
        mat4x2<f32>(vec2<f32>(268.0,234.0),vec2<f32>(268.0,196.0),vec2<f32>(244.0,189.0),vec2<f32>(205.0,189.0)));
    var nearest=1e10;
    var crossings=0.0;
    for(var i=0u;i<6u;i=i+1u){
        let hit=mouse_curve_distance(p,curves[i]);
        nearest=min(nearest,hit.x);
        crossings=crossings+hit.y;
    }
    let inside=u32(crossings)%2u==1u;
    let distance=select(1.0,-1.0,inside)*sqrt(nearest)*0.7;
    let aa=max(0.55*104.3/size.x,0.4);
    let coverage=1.0-smoothstep(-aa,aa,distance);
    let outline=1.0-smoothstep(stroke-aa,stroke+aa,-distance);
    let selected=(part==6.0 && p.x<205.0)||(part==7.0 && p.x>205.0);
    let fill=select(0.0,1.0,selected)*(1.0-smoothstep(265.0,295.0,p.y));
    let line_alpha=outline*0.85;
    let alpha=line_alpha+fill*(1.0-line_alpha);
    let ink=vec3<f32>(0.0176420,0.0703601,0.0512695);
    let rgb=(ink*line_alpha+selection_tint.rgb*fill*(1.0-line_alpha))/max(alpha,0.001);
    return vec4<f32>(rgb,alpha*coverage*selection_tint.a);
}

fn glass_tabs(in: VertexOut, lens: bool) -> vec4<f32> {
    let size = in.rounding.xy;
    let highlight = in.overlay_tint.x;
    let taper = in.overlay_tint.y;
    let foreground = in.overlay_tint.z;
    let dark_surface = foreground >= 0.179;
    let p = (in.local - vec2<f32>(0.5)) * size;
    let radius = size.y * 0.5 - 0.8;
    let rear = select(in.local.x, 1.0 - in.local.x, taper < 0.0);
    let squeeze = abs(taper) * (1.0 - smoothstep(0.0, 0.57, rear));
    let edge_x = max(abs(p.x) - (size.x * 0.5 - radius - 0.8), 0.0);
    let distance = length(vec2<f32>(edge_x, p.y * (1.0 + squeeze * 2.5))) - radius;
    let coverage = 1.0 - smoothstep(-0.62, 0.62, distance);
    let rim = exp(-max(0.0, -distance) * 0.31);

    // Resample the scene along the curve of the glass, keeping the center softly diffused.
    let bend = select(vec2<f32>(0.0), (in.local - vec2<f32>(0.5)) * vec2<f32>(0.016, 0.025) * rim, lens);
    let uv = in.uv - bend;
    var scenery = textureSampleLevel(picture, picture_sampler, uv, 0.0).rgb;
    if (lens) {
        let blur = vec2<f32>(0.0015, 0.0027);
        scenery = scenery * 0.44 +
            (textureSampleLevel(picture, picture_sampler, uv + blur, 0.0).rgb +
             textureSampleLevel(picture, picture_sampler, uv - blur, 0.0).rgb) * 0.28;
    }
    let base = select(in.tint.rgb, vec3<f32>(0.028, 0.084, 0.065), dark_surface);
    let art_mix = select(0.22, 0.12 + rim * 0.26, lens);
    var rgb = mix(base, scenery, art_mix);
    if (lens) {
        let near_light = 1.0 - smoothstep(0.0, 0.6, abs(in.local.x - highlight));
        let top = 1.0 - smoothstep(0.0, 0.58, in.local.y);
        let bottom = smoothstep(0.58, 1.0, in.local.y);
        let glint = rim * (0.22 + near_light * 0.75) * top;
        rgb = mix(rgb, vec3<f32>(1.0, 1.0, 0.97), glint);
        rgb = mix(rgb, vec3<f32>(0.125, 0.26, 0.216), bottom * rim * 0.25);
    } else {
        rgb = mix(rgb, vec3<f32>(0.96, 1.0, 0.95), rim * 0.16);
    }

    // Preserve readable captions when the interface font has a custom color.
    let light = dot(rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
    let brighter = clamp(((foreground + 0.05) * 4.5 - 0.05 - light) / max(1.0 - light, 0.0001), 0.0, 1.0);
    let darker = clamp((light - ((foreground + 0.05) / 4.5 - 0.05)) / max(light, 0.0001), 0.0, 1.0);
    rgb = select(mix(rgb, vec3<f32>(1.0), brighter), mix(rgb, vec3<f32>(0.0), darker), dark_surface);
    return vec4<f32>(rgb, in.tint.a * coverage);
}

@fragment fn fragment_main(in:VertexOut) -> @location(0) vec4<f32> {
    if (in.shape == 18.0) {
        // The spindle label turns under a fixed light. Grooves stay concentric.
        let p = in.local * 2.0 - 1.0;
        let r = length(p);
        let aa = max(fwidth(r), 0.002);
        let light = pow(abs(dot(p / max(r, 0.001), vec2<f32>(0.55, -0.835))), 8.0);
        let grooves = (0.5 + 0.5 * cos(r * 295.0)) * 0.016;
        var rgb = vec3<f32>(0.010, 0.021, 0.017) + vec3<f32>(grooves + light * 0.055);
        let turn = in.rounding.z;
        let stripe = dot(p, vec2<f32>(sin(turn + 0.47), cos(turn + 0.47)));
        let label = mix(vec3<f32>(0.10,0.19,0.16), vec3<f32>(0.73,0.72,0.49), smoothstep(0.012,0.024,abs(stripe + 0.06)));
        rgb = mix(rgb, label, 1.0 - smoothstep(0.35-aa,0.35+aa,r));
        rgb = mix(rgb, vec3<f32>(0.028), 1.0-smoothstep(0.018-aa,0.018+aa,r));
        return vec4<f32>(rgb, in.tint.a * (1.0-smoothstep(1.0-aa,1.0,r)));
    }
    if (in.shape == 16.0) {
        // Average the supersampled font mask across the current screen pixel.
        let dx = 0.25 * dpdx(in.uv);
        let dy = 0.25 * dpdy(in.uv);
        let coverage = 0.25 * (
            textureSampleLevel(picture, picture_sampler, in.uv - dx - dy, 0.0).a +
            textureSampleLevel(picture, picture_sampler, in.uv - dx + dy, 0.0).a +
            textureSampleLevel(picture, picture_sampler, in.uv + dx - dy, 0.0).a +
            textureSampleLevel(picture, picture_sampler, in.uv + dx + dy, 0.0).a);
        let texel = 1.0 / vec2<f32>(textureDimensions(picture));
        // Expand the mask underneath the ink for a fine, unbroken white outline.
        let rx = vec2<f32>(1.5 * texel.x, 0.0);
        let ry = vec2<f32>(0.0, 1.5 * texel.y);
        let rim = max(max(textureSampleLevel(picture, picture_sampler, in.uv - rx, 0.0).a,
                          textureSampleLevel(picture, picture_sampler, in.uv + rx, 0.0).a),
                      max(textureSampleLevel(picture, picture_sampler, in.uv - ry, 0.0).a,
                          textureSampleLevel(picture, picture_sampler, in.uv + ry, 0.0).a));
        let under = (1.0 - coverage) * rim * in.overlay_tint.a;
        let alpha = coverage + under;
        let rgb = (in.tint.rgb * coverage + in.overlay_tint.rgb * under) / max(alpha, 0.0001);
        return vec4<f32>(rgb, in.tint.a * alpha);
    }
    if (in.shape == 17.0) {
        let x = in.local.x;
        let curve = 0.57 + 0.38 * sin(3.14159 * x) - 0.48 * x;
        let d = abs(in.local.y - curve) * in.rounding.y;
        let aa = max(fwidth(in.local.y) * in.rounding.y, 0.3);
        let ends = smoothstep(0., 0.14, x) * (1. - smoothstep(0.72, 1., x));
        return vec4<f32>(in.tint.rgb, in.tint.a * ends * (1. - smoothstep(0.35, 0.35 + aa, d)));
    }
    if(in.shape>=5.0 && in.shape<=7.0){return mouse_shell(in.local,in.rounding.xy,in.shape,in.tint,in.rounding.z);}
    if (in.shape == 12.0 || in.shape == 13.0) {
        return glass_tabs(in, in.shape == 13.0);
    }
    // The archive uses dashed empty frames and a notched slot-number ribbon.
    if(in.shape==8.0){
        let pixel=in.local*in.rounding.xy;
        let edge=min(pixel,in.rounding.xy-pixel);
        let along=select(pixel.y,pixel.x,edge.y<edge.x);
        let dash=1.0-smoothstep(0.57,0.75,fract(along/7.0));
        return vec4<f32>(in.tint.rgb,in.tint.a*dash*(1.0-smoothstep(0.55,1.55,min(edge.x,edge.y))));
    }
    if(in.shape==9.0){
        let notch=1.0-0.18*(1.0-abs(2.0*in.local.x-1.0));
        return vec4<f32>(in.tint.rgb,in.tint.a*(1.0-smoothstep(notch-0.02,notch+0.02,in.local.y)));
    }
    if (in.shape == 14.0) {
        // A narrow underline with a single raised point at its center.
        let top = min(abs(in.local.x - 0.5) / 0.12, 1.0) * 0.68;
        let coverage = smoothstep(-0.08, 0.08, in.local.y - top);
        return vec4<f32>(in.tint.rgb, in.tint.a * coverage);
    }
    if (in.shape == 15.0) {
        // Staff dedication: red stores the glyph coverage, alpha the time the pen reaches it.
        let ink = textureSampleLevel(picture, picture_sampler, in.uv, 0.0);
        let progress = in.overlay_tint.x;
        let written = select(smoothstep(ink.a - 0.002, ink.a + 0.002, progress), 1.0, progress >= 1.0);
        return vec4<f32>(in.tint.rgb, in.tint.a * ink.r * written);
    }
    var color=textureSample(picture,picture_sampler,in.uv)*in.tint;
    // Fade the finished surface, not its artwork and veil independently. Otherwise
    // the thinning veil exposes a saturated copy of the scene halfway through a fade.
    color=vec4<f32>(mix(color.rgb,in.overlay_tint.rgb,in.overlay_tint.a),color.a);
    if(in.shape==3.0){
        // The settings surface uses its own daylight colors, never scene pixels.
        let p=clamp(in.local,vec2<f32>(0.0),vec2<f32>(1.0));
        let d=clamp(p.y*0.82+p.x*0.18,0.0,1.0);
        let a=vec3<f32>(0.2462,0.5776,0.4969); // #88c8bb, linear light
        let b=vec3<f32>(0.4072,0.6939,0.5395); // #abd9c2
        let c=vec3<f32>(0.5210,0.7682,0.3864); // #bfe3a7
        let base=select(mix(a,b,d/0.49),mix(b,c,(d-0.49)/0.51),d>0.49);
        let radius=length((p-vec2<f32>(1.0,0.0))*vec2<f32>(1.0,0.9));
        let daylight=1.0-smoothstep(0.0,0.85,radius);
        color=vec4<f32>(mix(base,vec3<f32>(0.9823,0.9823,0.9647),daylight*0.96),color.a);
    }
    if(in.rounding.z > 0.0){
        let p=(in.local-vec2<f32>(0.5))*in.rounding.xy;
        let radius=select(3.0,in.rounding.z,(p.x>0.0 && p.y>0.0) || in.shape==4.0);
        let q=abs(p)-in.rounding.xy*0.5+vec2<f32>(radius);
        let distance=length(max(q,vec2<f32>(0.0)))+min(max(q.x,q.y),0.0)-radius;
        color.a*=1.0-smoothstep(-0.7,0.7,distance);
        if(in.rounding.w>0.0){color.a*=smoothstep(-in.rounding.w-0.7,-in.rounding.w+0.7,distance);}
    }
    if(in.shape==11.0){return vec4<f32>(vec3<f32>(1.0)-color.rgb,color.a);}
    if(in.shape==3.0 || in.shape==4.0){return color;}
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
