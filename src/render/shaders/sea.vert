// Rings round the camera out to the horizon. SEA_VERTICES in ../renderer.rs counts them
const int SIDES = 48;
const float RINGS[6] = float[6](0.0, 60.0, 240.0, 860.0, 3000.0, 60000.0);
const int CORNERS[6] = int[6](0, 1, 2, 2, 1, 3);
out vec3 vPos;
out vec3 vMap;

void main() {
    int quad = gl_VertexID / 6, corner = CORNERS[gl_VertexID % 6];
    float turn = float(quad % SIDES + (corner & 1)) * (6.2831853 / float(SIDES));
    vec2 away = vec2(cos(turn), -sin(turn)) * RINGS[quad / SIDES + (corner >> 1)];
    vPos = vec3(uEye.x + away.x, 0.0, uEye.z + away.y);
    vMap = mapped(vPos, vec3(0.0));
    gl_Position = uView * vec4(vPos, 1.0);
    gl_Position.z = min(gl_Position.z, gl_Position.w);
}
