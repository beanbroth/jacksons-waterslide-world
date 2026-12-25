const float ROOM = 32.0;
out vec2 vUv;
out vec4 vColor;

float hash(float n) {
    return fract(sin(n * 91.345) * 47453.5453);
}

// A box of flakes that goes with the camera, each wrapping round to the far side as it leaves. Everything repeats
// with the clock
void main() {
    float i = float(gl_InstanceID);
    vUv = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0;
    float falls = 3.0 + floor(3.0 * hash(i + 0.3));
    vec3 pos = vec3(hash(i), hash(i + 0.5), hash(i + 0.7)) * ROOM;
    pos.y -= uEye.w / 6.2831853 * falls * ROOM;
    pos.x += sin(uEye.w * floor(6.0 + 6.0 * hash(i + 0.2)) + i) * 0.5;
    vec3 middle = uEye.xyz + normalize(uAhead.xyz) * ROOM * 0.4;
    pos = mod(pos - middle, ROOM) - ROOM * 0.5;
    float fade = 1.0 - smoothstep(ROOM * 0.35, ROOM * 0.5, max(max(abs(pos.x), abs(pos.y)), abs(pos.z)));
    pos += middle;
    float size = 0.035 + 0.045 * hash(i + 0.9);
    pos += (normalize(uRight.xyz) * vUv.x + normalize(uUp.xyz) * vUv.y) * size;
    gl_Position = uView * vec4(pos, 1.0);
    vColor = vec4(1.0, 1.0, 1.0, 1.0) * (fade * 0.9 * smoothstep(0.5, 2.0, gl_Position.w));
}
