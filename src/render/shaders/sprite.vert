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
    vec3 right = normalize(uRight.xyz), up = normalize(uUp.xyz), axis = iAxisSpin.xyz;
    vec2 turn = vec2(cos(spin), sin(spin));
    vLong = 0.0;
    if (iShape.y > 0.5) {
        up = normalize(cross(axis, abs(axis.y) < 0.9 ? vec3(0.0, 1.0, 0.0) : vec3(1.0, 0.0, 0.0)));
        right = cross(up, normalize(axis));
    } else {
        vec2 seen = vec2(dot(axis, right), dot(axis, up));
        float far = length(seen);
        vLong = far / size;
        // Turned to lie along its motion once it is long enough to show
        if (vLong > 0.2) turn = vec2(seen.y, -seen.x) / far;
    }
    vec3 x = right * turn.x + up * turn.y, y = up * turn.x - right * turn.y;
    vUv = vec2(corner.x, corner.y * (1.0 + vLong));
    vColor = vec4(iColor.rgb * iColor.rgb, iColor.a);
    vShape = int(iShape.x + 0.5);
    vSpin = spin;
    vec3 pos = iPosSize.xyz + (x * vUv.x + y * vUv.y) * size;
    vFog = fogged(iPosSize.xyz);
    gl_Position = uView * vec4(pos, 1.0);
}
