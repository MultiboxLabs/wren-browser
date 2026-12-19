/** Link a pair of shaders. The caller owns the resulting program. */
export function linkProgram(gl: WebGL2RenderingContext, vertex: string, fragment: string): WebGLProgram {
  const program = gl.createProgram();
  if (!program) throw new Error("Could not allocate WebGL program");

  const attach = (type: number, source: string) => {
    const shader = gl.createShader(type);
    if (!shader) throw new Error("Could not allocate WebGL shader");
    gl.shaderSource(shader, source);
    gl.compileShader(shader);
    gl.attachShader(program, shader);
    // The program keeps the shader alive until it too is deleted.
    gl.deleteShader(shader);
  };

  try {
    // Submit both shaders before waiting for the linker. Only ask for
    // individual compiler logs on failure.
    attach(gl.VERTEX_SHADER, vertex);
    attach(gl.FRAGMENT_SHADER, fragment);
    gl.linkProgram(program);
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) {
      const shaders = gl.getAttachedShaders(program) ?? [];
      const logs = [gl.getProgramInfoLog(program), ...shaders.map((shader) => gl.getShaderInfoLog(shader))];
      throw new Error(logs.filter(Boolean).join("\n") || "Could not link WebGL program");
    }
    return program;
  } catch (error) {
    gl.deleteProgram(program);
    throw error;
  }
}
