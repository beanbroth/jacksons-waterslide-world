out vec3 vDir;

void main() {
    vec2 at = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 4.0 - 1.0;
    vDir = uAhead.xyz + uRight.xyz * at.x + uUp.xyz * at.y;
    gl_Position = vec4(at, 1.0, 1.0);
}
