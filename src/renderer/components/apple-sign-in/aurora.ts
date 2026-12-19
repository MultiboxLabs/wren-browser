import { linkProgram } from "@/utils/webgl";
import { CURTAIN, LIGHT, SKY, VERTEX } from "./shaders";

/** Draw until the canvas goes away. Returns a stop function, or undefined if WebGL is unavailable. */
export function playAurora(canvas: HTMLCanvasElement, reduced: MediaQueryList, intensity: () => number) {
  const gl = canvas.getContext("webgl2", { antialias: false, depth: false });
  if (!gl) return;
  const aurora = createAurora(gl);
  if (!aurora) return;

  let frame = 0;
  let start = performance.now();
  let elapsed = 0;
  const draw = (now: number) => {
    if (reduced.matches) {
      // Only the canvas opacity changes. A resize draws the same still again.
      aurora.render(elapsed / 1000, 1);
      return;
    }
    elapsed = now - start;
    aurora.render(elapsed / 1000, intensity());
    frame = requestAnimationFrame(draw);
  };
  const refresh = () => {
    cancelAnimationFrame(frame);
    draw(performance.now());
  };
  const motionChanged = () => {
    // Resume from the frame that was on screen when Reduce Motion took effect.
    start = performance.now() - elapsed;
    refresh();
  };
  const observer = new ResizeObserver(([entry]) => {
    // Match the backing pixels, including when moving between displays.
    const { inlineSize, blockSize } = entry.devicePixelContentBoxSize[0];
    const width = Math.max(1, inlineSize);
    const height = Math.max(1, blockSize);
    if (canvas.width !== width) canvas.width = width;
    if (canvas.height !== height) canvas.height = height;
    aurora.resize();
    refresh();
  });
  observer.observe(canvas, { box: "device-pixel-content-box" });
  reduced.addEventListener("change", motionChanged);
  return () => {
    observer.disconnect();
    reduced.removeEventListener("change", motionChanged);
    cancelAnimationFrame(frame);
    aurora.release();
  };
}

// Build the two maps once and reuse them each frame. The last pass alone
// draws at the display's resolution. Each pass samples its input on texture unit 0.
function createAurora(gl: WebGL2RenderingContext) {
  // A later pass may fail to initialise. Release everything allocated so far
  // on that path too, while the canvas stays mounted for the CSS fallback.
  const dispose: (() => void)[] = [];
  const release = () => {
    gl.useProgram(null);
    for (const remove of dispose) remove();
  };

  const map = (fragment: string, height: number, format: number) => {
    const width = 1024;
    const program = linkProgram(gl, VERTEX, fragment);
    const texture = gl.createTexture();
    const target = gl.createFramebuffer();
    dispose.push(() => {
      gl.deleteProgram(program);
      gl.deleteFramebuffer(target);
      gl.deleteTexture(texture);
    });
    if (!texture || !target) throw new Error("Could not allocate aurora map");
    gl.bindTexture(gl.TEXTURE_2D, texture);
    gl.texStorage2D(gl.TEXTURE_2D, 1, format, width, height);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.bindFramebuffer(gl.FRAMEBUFFER, target);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, texture, 0);
    if (gl.checkFramebufferStatus(gl.FRAMEBUFFER) !== gl.FRAMEBUFFER_COMPLETE) {
      throw new Error("Incomplete aurora framebuffer");
    }
    const bind = () => {
      gl.useProgram(program);
      gl.bindFramebuffer(gl.FRAMEBUFFER, target);
      gl.viewport(0, 0, width, height);
    };
    return { program, texture, bind };
  };

  let curtain, light, sky;
  try {
    curtain = map(CURTAIN, 224, gl.R8);
    light = map(LIGHT, 160, gl.RGBA8);
    sky = linkProgram(gl, VERTEX, SKY);
  } catch {
    release();
    return;
  }
  dispose.push(() => gl.deleteProgram(sky));
  const clock = gl.getUniformLocation(curtain.program, "time");
  const size = gl.getUniformLocation(sky, "size");
  const brightness = gl.getUniformLocation(sky, "intensity");

  let width = 0;
  let height = 0;
  const resize = () => {
    width = gl.drawingBufferWidth;
    height = gl.drawingBufferHeight;
    gl.useProgram(sky);
    gl.uniform2f(size, width, height);
  };
  const render = (time: number, intensity: number) => {
    curtain.bind();
    gl.uniform1f(clock, time);
    gl.drawArrays(gl.TRIANGLES, 0, 3);

    light.bind();
    gl.bindTexture(gl.TEXTURE_2D, curtain.texture);
    gl.drawArrays(gl.TRIANGLES, 0, 3);

    gl.useProgram(sky);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.bindTexture(gl.TEXTURE_2D, light.texture);
    gl.viewport(0, 0, width, height);
    gl.uniform1f(brightness, intensity);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  };
  return { resize, render, release };
}
