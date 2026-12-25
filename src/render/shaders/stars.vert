out vec2 vUv;
out vec4 vColor;

float hash(float n) {
    return fract(sin(n * 91.345) * 47453.5453);
}

void main() {
    float i = float(gl_InstanceID);
    vUv = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0;
    float turn = hash(i) * 6.2831853, lift = 0.04 + 0.96 * pow(hash(i + 0.5), 1.4);
    vec3 dir = vec3(cos(turn) * sqrt(1.0 - lift * lift), lift, sin(turn) * sqrt(1.0 - lift * lift));
    float big = pow(hash(i + 0.25), 4.0);
    float twinkle = 0.75 + 0.25 * sin(uEye.w * floor(8.0 + 16.0 * hash(i + 0.75)) + i);
    vColor = vec4(mix(vec3(0.7, 0.85, 1.0), vec3(1.0, 0.92, 0.75), hash(i + 0.6)), 0.0)
        * (uSunColor.w * twinkle * (0.6 + 0.4 * big) * smoothstep(0.02, 0.25, lift) * step(dot(dir, uSun.xyz), 0.997));
    float size = mix(0.004, 0.011, big);
    vec3 off = normalize(uRight.xyz) * vUv.x + normalize(uUp.xyz) * vUv.y;
    gl_Position = (uView * vec4(dir + off * size, 0.0)).xyww;
}
