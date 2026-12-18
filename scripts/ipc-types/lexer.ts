// Rust source tokenizer used by `scripts/ipc-types/rust-parser.ts`.

export type TokenKind = "ident" | "string" | "char" | "lifetime" | "number" | "punct" | "doc";
export type Token = { kind: TokenKind; value: string; line: number };

export function tokenize(source: string, file: string): Token[] {
  const tokens: Token[] = [];
  let i = 0;
  let line = 1;
  const n = source.length;

  const isIdentStart = (c: string) => /[A-Za-z_]/.test(c);
  const isIdentCont = (c: string) => /[A-Za-z0-9_]/.test(c);

  while (i < n) {
    const ch = source[i]!;
    if (ch === "\n") {
      line++;
      i++;
      continue;
    }
    if (ch === " " || ch === "\t" || ch === "\r") {
      i++;
      continue;
    }

    // Line comments and outer doc comments (`/// ...`, not `////`).
    if (ch === "/" && source[i + 1] === "/") {
      const startLine = line;
      const isDoc = source[i + 2] === "/" && source[i + 3] !== "/";
      i += 2;
      if (isDoc) i++;
      const textStart = i;
      while (i < n && source[i] !== "\n") i++;
      if (isDoc) {
        const text = source.slice(textStart, i).trim();
        tokens.push({ kind: "doc", value: text, line: startLine });
      }
      continue;
    }

    // Nested block comments `/* ... */`.
    if (ch === "/" && source[i + 1] === "*") {
      let depth = 1;
      i += 2;
      while (i < n && depth > 0) {
        if (source[i] === "\n") {
          line++;
          i++;
        } else if (source[i] === "/" && source[i + 1] === "*") {
          depth++;
          i += 2;
        } else if (source[i] === "*" && source[i + 1] === "/") {
          depth--;
          i += 2;
        } else {
          i++;
        }
      }
      continue;
    }

    // Raw strings: r"...", r#"..."#, br"...", br#"..."#.
    if (
      (ch === "r" && (source[i + 1] === '"' || source[i + 1] === "#")) ||
      (ch === "b" && source[i + 1] === "r" && (source[i + 2] === '"' || source[i + 2] === "#"))
    ) {
      const startLine = line;
      if (ch === "b") i++;
      i++;
      let hashes = 0;
      while (i < n && source[i] === "#") {
        hashes++;
        i++;
      }
      if (source[i] === '"') {
        i++;
        const start = i;
        const closing = '"' + "#".repeat(hashes);
        const end = source.indexOf(closing, i);
        if (end === -1) throw new Error(`${file}:${startLine}: unterminated raw string`);
        const raw = source.slice(start, end);
        for (const c of raw) if (c === "\n") line++;
        i = end + closing.length;
        tokens.push({ kind: "string", value: raw, line: startLine });
        continue;
      }
      i -= hashes + 1;
    }

    if (ch === "b" && source[i + 1] === '"') {
      i++;
    }

    if (source[i] === '"') {
      const startLine = line;
      i++;
      let out = "";
      while (i < n && source[i] !== '"') {
        if (source[i] === "\\") {
          i++;
          const esc = source[i++];
          if (esc === "n") out += "\n";
          else if (esc === "t") out += "\t";
          else if (esc === "r") out += "\r";
          else if (esc === "\\") out += "\\";
          else if (esc === '"') out += '"';
          else out += esc ?? "";
        } else {
          if (source[i] === "\n") line++;
          out += source[i++];
        }
      }
      if (source[i] !== '"') throw new Error(`${file}:${startLine}: unterminated string literal`);
      i++;
      tokens.push({ kind: "string", value: out, line: startLine });
      continue;
    }

    if (ch === "b" && source[i + 1] === "'") {
      const startLine = line;
      i += 2;
      let val = "";
      if (source[i] === "\\") {
        val += source[i++]! + (source[i++] ?? "");
      } else {
        val += source[i++] ?? "";
      }
      if (source[i] === "'") i++;
      tokens.push({ kind: "char", value: val, line: startLine });
      continue;
    }

    if (ch === "'") {
      const startLine = line;
      if (source[i + 1] === "\\") {
        i += 2;
        let val = "\\";
        while (i < n && source[i] !== "'") val += source[i++];
        if (source[i] === "'") i++;
        tokens.push({ kind: "char", value: val, line: startLine });
        continue;
      }
      if (source[i + 2] === "'") {
        const val = source[i + 1]!;
        i += 3;
        tokens.push({ kind: "char", value: val, line: startLine });
        continue;
      }
      i++;
      const start = i;
      while (i < n && isIdentCont(source[i]!)) i++;
      tokens.push({ kind: "lifetime", value: source.slice(start, i), line: startLine });
      continue;
    }

    if (ch === "r" && source[i + 1] === "#" && isIdentStart(source[i + 2] ?? "")) {
      const startLine = line;
      i += 2;
      const start = i;
      while (i < n && isIdentCont(source[i]!)) i++;
      tokens.push({ kind: "ident", value: source.slice(start, i), line: startLine });
      continue;
    }

    if (isIdentStart(ch)) {
      const startLine = line;
      const start = i;
      while (i < n && isIdentCont(source[i]!)) i++;
      tokens.push({ kind: "ident", value: source.slice(start, i), line: startLine });
      continue;
    }

    if (/[0-9]/.test(ch)) {
      const startLine = line;
      const start = i;
      while (i < n && /[0-9a-zA-Z_.]/.test(source[i]!)) {
        if (source[i] === "." && source[i + 1] === ".") break;
        i++;
      }
      tokens.push({ kind: "number", value: source.slice(start, i), line: startLine });
      continue;
    }

    const two = source.slice(i, i + 2);
    if (two === "::" || two === "->" || two === "=>" || two === "..") {
      tokens.push({ kind: "punct", value: two, line });
      i += 2;
      continue;
    }

    tokens.push({ kind: "punct", value: ch, line });
    i++;
  }

  return tokens;
}
