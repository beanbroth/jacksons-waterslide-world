in vec2 vUv;
in vec4 vColor;
out vec4 color;

void main() {
    float d = 1.0 - min(dot(vUv, vUv), 1.0);
    color = vColor * (d * d);
}
