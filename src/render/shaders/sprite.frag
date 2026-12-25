in vec2 vUv;
in vec4 vColor;
flat in int vShape;
out vec4 color;

void main() {
    float d = length(vUv);
    float a;
    if (vShape == 2) a = smoothstep(0.25, 0.1, abs(d - 0.75));
    else if (vShape == 4) a = pow(max(1.0 - d, 0.0), 2.0);
    else if (vShape == 5) a = step(max(abs(vUv.x), abs(vUv.y)), 0.8);
    else a = smoothstep(1.0, 0.8, d);
    a *= vColor.a;
    color = vec4(vColor.rgb * a, a);
}
