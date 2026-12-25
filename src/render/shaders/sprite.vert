layout(location = 0) in vec4 iPosSize;
layout(location = 1) in vec4 iAxisSpin;
layout(location = 2) in vec4 iColor;
layout(location = 3) in vec4 iShape;
uniform mat4 uView;
out vec2 vUv;
out vec4 vColor;
flat out int vShape;

void main() {
    vec2 corner = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0;
    vUv = corner;
    vColor = iColor;
    vShape = int(iShape.x + 0.5);
    vec3 right = normalize(vec3(uView[0].x, uView[1].x, uView[2].x));
    vec3 up = normalize(vec3(uView[0].y, uView[1].y, uView[2].y));
    float c = cos(iAxisSpin.w), s = sin(iAxisSpin.w);
    vec2 turned = vec2(corner.x * c - corner.y * s, corner.x * s + corner.y * c);
    vec3 pos = iPosSize.xyz + (right * turned.x + up * turned.y) * iPosSize.w + iAxisSpin.xyz * corner.y;
    gl_Position = uView * vec4(pos, 1.0);
}
