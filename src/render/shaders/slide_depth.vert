layout(location = 0) in vec3 aPos;

void main() {
    gl_Position = vec4((uShadow * vec4(aPos, 1.0)).xyz * 2.0 - 1.0, 1.0);
}
