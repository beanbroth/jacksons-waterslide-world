layout(location = 0) in vec4 iPosSize;
layout(location = 1) in vec4 iAxisSpin;
layout(location = 2) in vec4 iColor;
layout(location = 3) in vec4 iShape;
uniform mat4 uView;
uniform vec3 uEye;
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
    vec3 axis = iAxisSpin.xyz;
    float along = length(axis);
    float spin = iAxisSpin.w;
    if (iShape.y > 0.5) {
        right = normalize(cross(axis, abs(axis.y) > 0.5 ? vec3(0.0, 0.0, 1.0) : vec3(0.0, 1.0, 0.0)));
        up = cross(right, axis);
        axis = vec3(0.0);
    } else if (along > 0.001) {
        up = axis / along;
        right = normalize(cross(up, iPosSize.xyz - uEye) + right * 0.0001);
        spin = 0.0;
    }
    float c = cos(spin), s = sin(spin);
    vec2 turned = vec2(corner.x * c - corner.y * s, corner.x * s + corner.y * c);
    vec3 pos = iPosSize.xyz + (right * turned.x + up * turned.y) * iPosSize.w + axis * corner.y;
    gl_Position = uView * vec4(pos, 1.0);
}
