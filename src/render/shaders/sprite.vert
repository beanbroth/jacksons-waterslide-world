layout(location = 0) in vec4 iPosSize;
layout(location = 1) in vec4 iAxisSpin;
layout(location = 2) in vec4 iColor;
layout(location = 3) in vec4 iShape;
out vec2 vUv;
out vec4 vColor;
out vec4 vFog;
flat out int vShape;
flat out float vLong;
flat out float vSpin;

void main() {
    vec2 corner = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0;
    float size = max(iPosSize.w, 1e-4), spin = iAxisSpin.w;
    vec3 right = normalize(uRight.xyz), up = normalize(uUp.xyz), axis = iAxisSpin.xyz, reach = vec3(0.0);
    vLong = 0.0;
    if (iShape.y > 0.5) {
        axis = normalize(axis);
        right = normalize(cross(axis, abs(axis.y) > 0.5 ? vec3(0.0, 0.0, 1.0) : vec3(0.0, 1.0, 0.0)));
        up = cross(right, axis);
    } else {
        // How long it looks from here. The quad runs along the true axis, with ends that face the eye
        vec3 look = normalize(iPosSize.xyz - uEye.xyz);
        vec3 seen = axis - look * dot(axis, look);
        float far = length(seen);
        if (far > 0.2 * size) {
            vLong = far / size;
            up = seen / far;
            right = cross(look, up);
            reach = axis;
            spin = 0.0;
        }
    }
    vec2 turn = vec2(cos(spin), sin(spin));
    vec3 off = right * dot(corner, vec2(turn.x, -turn.y)) + up * dot(corner, turn.yx);
    vUv = vec2(corner.x, corner.y * (1.0 + vLong));
    vColor = vec4(iColor.rgb * iColor.rgb, iColor.a);
    vShape = int(iShape.x + 0.5);
    vSpin = iAxisSpin.w;
    vFog = fogged(iPosSize.xyz);
    gl_Position = uView * vec4(iPosSize.xyz + off * size + reach * corner.y, 1.0);
}
