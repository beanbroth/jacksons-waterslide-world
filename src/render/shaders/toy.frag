in vec3 vPos;
in vec3 vNormal;
in vec3 vColor;
in vec2 vLook;
out vec4 color;

void main() {
    vec3 toEye = uEye - vPos;
    float far = length(toEye);
    color = finish(lit(vColor * vColor, normalize(vNormal), toEye / far, vLook.x, vLook.y), far);
}
