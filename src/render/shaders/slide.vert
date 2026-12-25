layout(location = 0) in vec3 aPos;
layout(location = 1) in vec2 aFlow;
layout(location = 2) in vec3 aNormal;
layout(location = 3) in vec4 aColor;
uniform mat4 uView;
out vec3 vPos;
out vec3 vNormal;
out vec2 vFlow;
out vec4 vColor;

void main() {
    vPos = aPos;
    vNormal = aNormal;
    vFlow = aFlow;
    vColor = aColor;
    gl_Position = uView * vec4(aPos, 1.0);
}
