layout(location = 0) in vec3 aPos;
layout(location = 1) in vec2 aUv;
layout(location = 2) in vec4 aLook;
out vec2 vUv;
out vec4 vLook;
out vec4 vFog;

void main() {
    vUv = aUv;
    vLook = vec4(aLook.xy / 255.0, aLook.z, aLook.w / 255.0);
    vFog = fogged(aPos);
    gl_Position = uView * vec4(aPos, 1.0);
}
