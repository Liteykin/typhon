// A coiled line whose thickness is a picture. The line starts in the middle, and ends on the left, heading down.

const ROW = 256; // steps in a row of the texture

const VERTEX = `#version 300 es
in vec2 corner;
void main() { gl_Position = vec4(corner, 0, 1); }`;

const FRAGMENT = `#version 300 es
precision highp float;
precision highp sampler2D;

uniform sampler2D line;     // the thickness of each step, in rows of ROW
uniform int steps;          // how many there are
uniform float turns, radius;
uniform vec2 center, drawn; // from where to where the line is drawn, in turns
uniform vec3 ink, glow;
uniform float night;        // 0 draws dark on light, 1 light on dark
uniform float eye;          // 1 for the eye, 0 for bytes
uniform float spin, pupil;
uniform vec2 gaze;
uniform vec2 lit;           // the part of the bytes that glows, in turns
out vec4 color;

const float TAU = 6.283185307;
const float IRIS = 0.45, SLIT = 0.33; // as in eye.py
const int ROW = ${ROW};

float at(int step) {
  int i = clamp(step, 0, steps - 1);
  return texelFetch(line, ivec2(i % ROW, i / ROW), 0).r;
}

// The thickness between two steps of the line.
float along(float turn, float each) {
  float step = max(turn, 0.) * each;
  return mix(at(int(step)), at(int(step) + 1), fract(step));
}

float angle(vec2 p) { return fract((TAU / 2. - atan(p.y, p.x)) / TAU); }

// How bright the picture of the line is at any place, also between two turns of the line.
float picture(vec2 p) {
  float each = float(steps - 1) / turns, a = angle(p);
  float turn = max(length(p) * turns - a, 0.), inner = floor(turn);
  return (0.94 - mix(along(inner + a, each), along(inner + 1. + a, each), turn - inner)) / 0.82;
}

mat2 turned(float by) { return mat2(cos(by), sin(by), -sin(by), cos(by)); }

float looking(vec2 p) {
  float far = length(p);
  // The storm turns around the eye. Between them it is dark, so nobody sees the seam.
  if (far > IRIS + 0.02) return picture(turned(spin) * p);
  vec2 q = p - gaze * smoothstep(IRIS + 0.02, IRIS * 0.5, far);
  float bright = picture(q);
  float side = abs(q.x) - pupil * (1. - q.y * q.y / (SLIT * SLIT));
  bright *= abs(q.y) < SLIT ? smoothstep(-0.006, 0.01, side) : 1.;
  vec2 window = vec2(dot(q, vec2(.8, .6)) + 0.23, dot(q, vec2(.6, -.8)) - 0.06) / vec2(0.036, 0.075);
  return max(bright, smoothstep(1.1, 0.9, length(window)));
}

void main() {
  vec2 p = (vec2(gl_FragCoord.x, 2. * center.y - gl_FragCoord.y) - center) / radius;
  float far = length(p), a = angle(p);
  float turn = far * turns - a, k = max(floor(turn + 0.5), 0.), here = k + a;
  vec2 middle = p / max(far, 1e-4) * here / turns;

  float thick, shine = 0.;
  if (eye > 0.5) {
    float bright = looking(middle);
    thick = 0.12 + 0.82 * mix(1. - bright, bright * smoothstep(0.98, 0.6, here / turns), night);
    shine = smoothstep(IRIS + 0.01, IRIS - 0.06, far);
  } else {
    // Each byte is as long as every other, so the turns further outside have more of them.
    float part = here / turns;
    thick = 0.1 + 0.84 * at(int(part * part * float(steps)));
    shine = step(lit.x, here) * step(here, lit.y);
  }
  float pixel = turns / radius;
  float cover = clamp((thick / 2. - abs(turn - k)) / pixel + 0.5, 0., 1.);
  cover *= step(drawn.x, here) * step(here, min(drawn.y, turns));
  float inside = shine * step(drawn.x, here) * step(here, drawn.y);

  // By day the glow lies below the line, and at night the line itself glows.
  vec4 below = vec4(glow, 1.) * inside * (1. - night);
  vec4 above = vec4(mix(ink, glow, shine * night), 1.) * cover;
  color = above + below * (1. - above.a);
}`;

const UNIFORMS = ["steps", "turns", "radius", "center", "drawn", "ink", "glow", "night", "eye", "spin", "pupil", "gaze",
  "lit"];

function compiled(gl, kind, source) {
  const shader = gl.createShader(kind);
  gl.shaderSource(shader, source);
  gl.compileShader(shader);
  return shader;
}

/** A color of the style sheet as three numbers from 0 to 1. */
function numbers(color) {
  const [red, green, blue] = color.match(/[\d.]+/g).map(Number);
  return color.startsWith("color(") ? [red, green, blue] : [red / 255, green / 255, blue / 255];
}

export class Coil {
  // What the next frame shows. Whoever changes it calls `draw`.
  drawn = [0, 1e4];
  spin = 0;
  pupil = 0;
  gaze = [0, 0];
  lit = [1, 0];

  /** `widths` has how thick the line is at each step, from 0 to 1. Raises an error if the browser has no WebGL 2. */
  constructor(canvas, widths, turns, { eye = true } = {}) {
    const gl = canvas.getContext("webgl2", { antialias: false, powerPreference: "low-power" });
    if (!gl) throw new Error("no WebGL 2");
    const program = gl.createProgram();
    gl.attachShader(program, compiled(gl, gl.VERTEX_SHADER, VERTEX));
    gl.attachShader(program, compiled(gl, gl.FRAGMENT_SHADER, FRAGMENT));
    gl.linkProgram(program);
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(program));
    gl.useProgram(program);
    // One triangle that is larger than the canvas.
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
    const corner = gl.getAttribLocation(program, "corner");
    gl.enableVertexAttribArray(corner);
    gl.vertexAttribPointer(corner, 2, gl.FLOAT, false, 0, 0);

    const rows = Math.ceil(widths.length / ROW), texels = new Float32Array(rows * ROW);
    texels.set(widths);
    gl.bindTexture(gl.TEXTURE_2D, gl.createTexture());
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.R32F, ROW, rows, 0, gl.RED, gl.FLOAT, texels);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);

    this.canvas = canvas;
    this.gl = gl;
    this.turns = turns;
    this.at = Object.fromEntries(UNIFORMS.map((name) => [name, gl.getUniformLocation(program, name)]));
    gl.uniform1i(this.at.steps, widths.length);
    gl.uniform1f(this.at.turns, turns);
    gl.uniform1f(this.at.eye, eye ? 1 : 0);
  }

  draw() {
    const { canvas, gl, at } = this;
    // More than two dots for each point can't be seen in lines this thin.
    const scale = Math.min(devicePixelRatio, 2);
    const width = Math.round(canvas.clientWidth * scale), height = Math.round(canvas.clientHeight * scale);
    if (canvas.width !== width || canvas.height !== height) Object.assign(canvas, { width, height });
    gl.viewport(0, 0, width, height);
    const style = getComputedStyle(canvas), ink = numbers(style.color);
    gl.uniform2f(at.center, width / 2, height / 2);
    gl.uniform1f(at.radius, width / 2 - 2 * scale);
    gl.uniform3fv(at.ink, ink);
    gl.uniform3fv(at.glow, numbers(style.outlineColor));
    gl.uniform1f(at.night, Math.min(Math.max((ink[1] - 0.15) / 0.7, 0), 1));
    gl.uniform1f(at.spin, this.spin);
    gl.uniform1f(at.pupil, this.pupil);
    gl.uniform2fv(at.gaze, this.gaze);
    gl.uniform2fv(at.drawn, this.drawn);
    gl.uniform2fv(at.lit, this.lit);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  }
}
