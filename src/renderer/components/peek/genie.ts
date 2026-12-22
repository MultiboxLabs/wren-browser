// Draw a Peek in the canvas while its live <wren-view> cannot follow
// the bend. The page, rounded corners, edge and shadow share one mesh.
// Its texture coordinates stay fixed as the rows move (bend.ts).

import type { Card, Frame, Size } from "./bend";
import { linkProgram } from "@/utils/webgl";

/** Drop and blur in points of the resting card, and the shadow's opacity. */
export type Shadow = { drop: number; blur: number; alpha: number };

// Enough rows to follow the bend and columns to keep text from shearing
// along the diagonals of the triangles. Only the shadow uses the outer ring.
const ROWS = 48;
const COLUMNS = 16;
// Each axis needs one more vertex than cells, plus two for the shadow.
const VERTICES_PER_ROW = COLUMNS + 3;
const ROW_STRIDE = VERTICES_PER_ROW * 2; // Two coordinates per vertex.
const BUFFER_LENGTH = (ROWS + 3) * ROW_STRIDE;

const VERTEX = `#version 300 es
layout(location = 0) in vec2 place;
layout(location = 1) in vec2 uv;
uniform vec2 box;
out vec2 at;
void main() {
  at = uv;
  gl_Position = vec4(place.x / box.x * 2.0 - 1.0, 1.0 - place.y / box.y * 2.0, 0.0, 1.0);
}`;

// How far outside the card's rounded shape a point of it is, in its points.
const SHAPE = `
uniform vec2 size;
uniform vec2 corners;
float outsideOf(vec2 point) {
  float corner = point.y < 0.0 ? corners.x : corners.y;
  vec2 q = abs(point) - (size * 0.5 - corner);
  return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - corner;
}`;

const CARD = `#version 300 es
precision highp float;
in vec2 at;
uniform sampler2D picture;
uniform vec4 cover;
uniform float opacity;
uniform float edge;
out vec4 colour;
${SHAPE}
void main() {
  float outside = outsideOf((at - 0.5) * size);
  float pixel = max(fwidth(outside), 1e-4);
  float inside = clamp(0.5 - outside / pixel, 0.0, 1.0);
  // A point wide, as .peek-edge is.
  float line = clamp((outside + 1.0) / pixel + 0.5, 0.0, 1.0) * edge;
  vec3 page = mix(texture(picture, at).rgb, cover.rgb, cover.a);
  vec3 drawn = mix(page, vec3(1.0), line);
  float alpha = inside * opacity;
  colour = vec4(drawn * alpha, alpha);
}`;

// The card's shadow, `shadow` its drop, blur and opacity (`Shadow`). A blur
// fades across about twice its radius, as CSS's does, half dark at the
// shape's edge.
const SHADOW = `#version 300 es
precision highp float;
in vec2 at;
uniform float opacity;
uniform vec3 shadow;
out vec4 colour;
${SHAPE}
void main() {
  float outside = outsideOf((at - 0.5) * size - vec2(0.0, shadow.x));
  float alpha = shadow.z * opacity * (1.0 - smoothstep(-shadow.y, shadow.y, outside));
  colour = vec4(0.0, 0.0, 0.0, alpha);
}`;

/** A canvas a card can be drawn bending in. */
export class Genie {
  private readonly gl: WebGL2RenderingContext;
  private readonly card: WebGLProgram;
  private readonly shadow: WebGLProgram;
  private readonly mesh: Mesh;
  private picture: WebGLTexture | null = null;
  private readonly uniforms = new Map<WebGLProgram, Map<string, WebGLUniformLocation | null>>();

  /** The genie of `canvas`, or null where it can't draw one. */
  static of(canvas: HTMLCanvasElement): Genie | null {
    const gl = canvas.getContext("webgl2", { premultipliedAlpha: true, antialias: true });
    if (!gl) return null;
    try {
      return new Genie(gl);
    } catch {
      return null;
    }
  }

  private constructor(gl: WebGL2RenderingContext) {
    this.gl = gl;
    this.card = linkProgram(gl, VERTEX, CARD);
    this.shadow = linkProgram(gl, VERTEX, SHADOW);
    this.mesh = new Mesh(gl);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
  }

  /** Copy the capture, retaining any background colour still covering it during the reveal. */
  show(image: ImageBitmap | null, colour: string, cover = 0) {
    const gl = this.gl;
    gl.useProgram(this.card);
    const overlay = this.uniform(this.card, "cover");
    if (image && cover > 0) {
      const [r, g, b] = rgba(colour);
      gl.uniform4f(overlay, r / 255, g / 255, b / 255, cover);
    } else {
      gl.uniform4f(overlay, 0, 0, 0, 0);
    }
    this.picture ??= gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, this.picture);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    if (image) {
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, image);
      gl.generateMipmap(gl.TEXTURE_2D);
      // Smooth as it is drawn far smaller than it is.
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    } else {
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, rgba(colour));
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    }
  }

  /** Draw a frame in the canvas, with corners and shadow measured in the resting card's space. */
  draw(box: Size, card: Card, frame: Frame, edge: number, shadow?: Shadow) {
    const gl = this.gl;
    const canvas = gl.canvas;
    const scale = window.devicePixelRatio || 1;
    const width = Math.round(box.width * scale);
    const height = Math.round(box.height * scale);
    if (canvas.width !== width || canvas.height !== height) {
      canvas.width = width;
      canvas.height = height;
    }
    gl.viewport(0, 0, width, height);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);

    const reach = shadow ? shadow.drop + shadow.blur + 1 : 0;
    this.mesh.update(frame.row, reach / Math.max(1, card.width), reach / Math.max(1, card.height));

    const largest = Math.min(card.width, card.height) / 2;
    const shared = (program: WebGLProgram) => {
      gl.useProgram(program);
      gl.uniform2f(this.uniform(program, "box"), box.width, box.height);
      gl.uniform2f(this.uniform(program, "size"), card.width, card.height);
      gl.uniform2f(
        this.uniform(program, "corners"),
        Math.min(frame.corner.top, largest),
        Math.min(frame.corner.bottom, largest)
      );
      gl.uniform1f(this.uniform(program, "opacity"), frame.opacity);
    };

    if (shadow && shadow.alpha > 0) {
      shared(this.shadow);
      gl.uniform3f(this.uniform(this.shadow, "shadow"), shadow.drop, shadow.blur, shadow.alpha);
      this.mesh.draw("shadow");
    }

    shared(this.card);
    gl.uniform1f(this.uniform(this.card, "edge"), edge);
    this.mesh.draw("card");
  }

  /** Release the drawing surface, the full capture and all its mip levels. */
  clear() {
    if (!this.picture) return;
    const gl = this.gl;
    gl.deleteTexture(this.picture);
    this.picture = null;
    gl.canvas.width = 1;
    gl.canvas.height = 1;
    gl.clear(gl.COLOR_BUFFER_BIT);
  }

  // The uniform `name` of `program`, looked up once.
  private uniform(program: WebGLProgram, name: string): WebGLUniformLocation | null {
    let found = this.uniforms.get(program);
    if (!found) this.uniforms.set(program, (found = new Map()));
    if (!found.has(name)) found.set(name, this.gl.getUniformLocation(program, name));
    return found.get(name) ?? null;
  }
}

// The first indices cover the card. Drawing the rest as well extends
// the same surface past all four edges for the shadow.
class Mesh {
  private readonly gl: WebGL2RenderingContext;
  private readonly vertices: WebGLVertexArrayObject;
  private readonly positions = new Float32Array(BUFFER_LENGTH);
  private readonly uvs = new Float32Array(BUFFER_LENGTH);
  private readonly positionBuffer: WebGLBuffer;
  private readonly uvBuffer: WebGLBuffer;
  private readonly count: { card: number; shadow: number };
  private across = -1;
  private down = -1;

  constructor(gl: WebGL2RenderingContext) {
    this.gl = gl;
    this.vertices = gl.createVertexArray();
    gl.bindVertexArray(this.vertices);
    this.positionBuffer = attribute(gl, 0, this.positions);
    this.uvBuffer = attribute(gl, 1, this.uvs);

    const card: number[] = [];
    const ring: number[] = [];
    for (let row = 0; row < ROWS + 2; row++) {
      for (let column = 0; column < COLUMNS + 2; column++) {
        const outside = row === 0 || column === 0 || row > ROWS || column > COLUMNS;
        const a = row * VERTICES_PER_ROW + column;
        const b = a + VERTICES_PER_ROW;
        (outside ? ring : card).push(a, a + 1, b, a + 1, b + 1, b);
      }
    }
    this.count = { card: card.length, shadow: card.length + ring.length };
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, new Uint16Array([...card, ...ring]), gl.STATIC_DRAW);
    gl.bindVertexArray(null);
  }

  /** Sample each horizontal row once. Only the positions change during travel. */
  update(rowAt: Frame["row"], across: number, down: number) {
    if (this.across !== across || this.down !== down) this.map(across, down);
    const points = this.positions;
    for (let row = 0; row <= ROWS; row++) {
      const { left, width, y } = rowAt(row / ROWS);
      let index = (row + 1) * ROW_STRIDE;
      for (let column = 0; column < VERTICES_PER_ROW; column++) {
        points[index] = left + width * this.uvs[index];
        points[index + 1] = y;
        index += 2;
      }
    }

    // Continue the slope of each end past the card by the shadow's reach.
    const extra = down * ROWS;
    for (let i = 0; i < ROW_STRIDE; i++) {
      const top = ROW_STRIDE + i;
      const bottom = (ROWS + 1) * ROW_STRIDE + i;
      points[top - ROW_STRIDE] = points[top] + (points[top] - points[top + ROW_STRIDE]) * extra;
      points[bottom + ROW_STRIDE] = points[bottom] + (points[bottom] - points[bottom - ROW_STRIDE]) * extra;
    }
    const gl = this.gl;
    gl.bindBuffer(gl.ARRAY_BUFFER, this.positionBuffer);
    gl.bufferSubData(gl.ARRAY_BUFFER, 0, points);
  }

  draw(layer: "card" | "shadow") {
    const gl = this.gl;
    gl.bindVertexArray(this.vertices);
    gl.drawElements(gl.TRIANGLES, this.count[layer], gl.UNSIGNED_SHORT, 0);
    gl.bindVertexArray(null);
  }

  // The entire page always maps to the inner grid. Only the shadow
  // samples coordinates beyond it, measured in fractions of the card.
  private map(across: number, down: number) {
    this.across = across;
    this.down = down;
    const share = (index: number, count: number, beyond: number) =>
      index < 0 ? -beyond : index > count ? 1 + beyond : index / count;
    let index = 0;
    for (let row = -1; row <= ROWS + 1; row++) {
      for (let column = -1; column <= COLUMNS + 1; column++) {
        this.uvs[index++] = share(column, COLUMNS, across);
        this.uvs[index++] = share(row, ROWS, down);
      }
    }
    const gl = this.gl;
    gl.bindBuffer(gl.ARRAY_BUFFER, this.uvBuffer);
    gl.bufferSubData(gl.ARRAY_BUFFER, 0, this.uvs);
  }
}

// A buffer of `values`, two to a point, fed to the attribute at `location`
// of the vertex array bound.
function attribute(gl: WebGL2RenderingContext, location: number, values: Float32Array): WebGLBuffer {
  const buffer = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
  gl.bufferData(gl.ARRAY_BUFFER, values, gl.DYNAMIC_DRAW);
  gl.enableVertexAttribArray(location);
  gl.vertexAttribPointer(location, 2, gl.FLOAT, false, 0, 0);
  return buffer;
}

// `colour`, any colour CSS takes, as one pixel's red, green, blue and alpha.
function rgba(colour: string): Uint8Array {
  const canvas = new OffscreenCanvas(1, 1);
  const context = canvas.getContext("2d")!;
  context.fillStyle = colour;
  context.fillRect(0, 0, 1, 1);
  return new Uint8Array(context.getImageData(0, 0, 1, 1).data);
}
