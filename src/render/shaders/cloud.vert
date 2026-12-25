out vec2 vUv;
out vec3 vSun;
out vec3 vFog;
out float vLow;

float hash(float n) {
    return fract(sin(n * 78.233) * 43758.5453);
}

// Hung on the sky, never nearer: a ring of big ones low down and smaller ones above
void main() {
    float i = float(gl_InstanceID);
    vec2 corner = vec2(gl_VertexID & 1, gl_VertexID >> 1);
    float high = float(gl_InstanceID % 3 == 2);
    float turn = (i + hash(i + 3.0) * 0.8) / 18.0 * 6.2831853 + uSwell.w * 0.0;
    float lift = mix(0.05 + 0.1 * hash(i + 7.0), 0.28 + 0.3 * hash(i + 11.0), high);
    float wide = mix(0.17, 0.12, high) * (0.7 + 0.7 * hash(i + 17.0));
    vec3 middle = normalize(vec3(cos(turn), lift, sin(turn)));
    vec3 right = normalize(cross(middle, vec3(0.0, 1.0, 0.0))), up = cross(right, middle);
    vec2 at = corner * 2.0 - 1.0;
    if (hash(i + 23.0) > 0.5) at.x = -at.x;
    vec3 dir = middle + (right * at.x + up * at.y * 0.5) * wide;
    vUv = (corner + vec2(gl_InstanceID & 1, (gl_InstanceID >> 1) & 1)) * 0.5;
    vSun = vec3(dot(uSun.xyz, right) * sign(at.x * (corner.x - 0.5)), dot(uSun.xyz, up), -dot(uSun.xyz, middle));
    vFog = sky(normalize(dir));
    vLow = dir.y;
    gl_Position = (uView * vec4(dir, 0.0)).xyww;
}
