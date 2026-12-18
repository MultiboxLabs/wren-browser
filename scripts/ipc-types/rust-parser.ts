// Rust AST types, recursive-descent item parser, and `#[serde(...)]`
// attribute parser used by `scripts/ipc-types.ts`.
export { type Token, type TokenKind, tokenize } from "./lexer.ts";
import type { Token, TokenKind } from "./lexer.ts";

// --- AST types ---

export type SerdeRenameRule =
  | "lowercase"
  | "UPPERCASE"
  | "PascalCase"
  | "camelCase"
  | "snake_case"
  | "SCREAMING_SNAKE_CASE"
  | "kebab-case"
  | "SCREAMING-KEBAB-CASE";

export type SerdeContainerAttrs = {
  renameAll?: SerdeRenameRule;
  renameAllFields?: SerdeRenameRule;
  rename?: string;
  tag?: string;
  content?: string;
  untagged?: boolean;
  transparent?: boolean;
  unknown: { name: string; line: number }[];
};

export type SerdeFieldAttrs = {
  rename?: string;
  flatten?: boolean;
  skip?: boolean;
  skipSerializing?: boolean;
  skipDeserializing?: boolean;
  skipSerializingIf?: string;
  hasDefault?: boolean;
  unknown: { name: string; line: number }[];
};

export type SerdeVariantAttrs = {
  rename?: string;
  renameAll?: SerdeRenameRule;
  skip?: boolean;
  skipSerializing?: boolean;
  skipDeserializing?: boolean;
  unknown: { name: string; line: number }[];
};

export type RustType =
  | { kind: "unit" }
  | { kind: "tuple"; items: RustType[] }
  | { kind: "array"; elem: RustType; len: number }
  | { kind: "slice"; elem: RustType }
  | { kind: "path"; segments: string[]; args: RustType[]; line: number };

export type StructField = {
  name: string;
  type: RustType;
  docs: string[];
  serde: SerdeFieldAttrs;
  line: number;
};

export type StructDef = {
  kind: "struct";
  name: string;
  modulePath: string[];
  file: string;
  line: number;
  docs: string[];
  typeParams: string[];
  serialize: boolean;
  deserialize: boolean;
  serde: SerdeContainerAttrs;
  shape: "unit" | "tuple" | "named";
  fields: StructField[];
  tupleFields: { type: RustType; serde: SerdeFieldAttrs; line: number }[];
};

export type EnumVariant = {
  name: string;
  docs: string[];
  serde: SerdeVariantAttrs;
  line: number;
  shape: "unit" | "tuple" | "named";
  fields: StructField[];
  tupleFields: { type: RustType; line: number }[];
};

export type EnumDef = {
  kind: "enum";
  name: string;
  modulePath: string[];
  file: string;
  line: number;
  docs: string[];
  typeParams: string[];
  serialize: boolean;
  deserialize: boolean;
  serde: SerdeContainerAttrs;
  variants: EnumVariant[];
};

export type TypeAliasDef = {
  kind: "alias";
  name: string;
  modulePath: string[];
  file: string;
  line: number;
  docs: string[];
  typeParams: string[];
  target: RustType;
};

export type RustItem = StructDef | EnumDef | TypeAliasDef;

export type UseBinding = {
  /** Path segments (`crate`, `super`, `self`, child submodule, or external crate). */
  path: string[];
  isPub: boolean;
};

export type ParsedModule = {
  file: string;
  modulePath: string[];
  items: Map<string, RustItem>;
  itemOrder: string[];
  uses: Map<string, UseBinding>;
  tokens: Token[];
};

// --- Recursive-descent Rust item parser ---

export class Parser {
  pos = 0;
  constructor(
    private readonly tokens: Token[],
    private readonly file: string
  ) {}

  eof(): boolean {
    return this.pos >= this.tokens.length;
  }

  peek(offset = 0): Token | undefined {
    return this.tokens[this.pos + offset];
  }

  next(): Token {
    const tok = this.tokens[this.pos++];
    if (!tok) throw new Error(`${this.file}: unexpected end of file`);
    return tok;
  }

  is(kind: TokenKind, value?: string): boolean {
    const t = this.peek();
    return t !== undefined && t.kind === kind && (value === undefined || t.value === value);
  }

  eat(kind: TokenKind, value?: string): Token | undefined {
    if (this.is(kind, value)) return this.next();
    return undefined;
  }

  expect(kind: TokenKind, value?: string): Token {
    const t = this.next();
    if (t.kind !== kind || (value !== undefined && t.value !== value)) {
      throw new Error(`${this.file}:${t.line}: expected ${value ?? kind}, got ${t.value}`);
    }
    return t;
  }

  skipDocs(): string[] {
    const docs: string[] = [];
    while (this.is("doc")) docs.push(this.next().value);
    return docs;
  }

  skipBalanced(open: string, close: string) {
    this.expect("punct", open);
    let depth = 1;
    while (!this.eof() && depth > 0) {
      const t = this.next();
      if (t.kind === "punct" && t.value === open) depth++;
      else if (t.kind === "punct" && t.value === close) depth--;
    }
  }

  parseOuterMeta(): {
    docs: string[];
    derives: string[];
    serdeMeta: Token[][];
    isCfgTest: boolean;
  } {
    const docs: string[] = [];
    const derives: string[] = [];
    const serdeMeta: Token[][] = [];
    let isCfgTest = false;

    while (!this.eof()) {
      if (this.is("doc")) {
        docs.push(this.next().value);
        continue;
      }
      if (this.is("punct", "#") && this.peek(1)?.value === "[") {
        this.next();
        this.next();
        const inner: Token[] = [];
        let depth = 1;
        while (!this.eof() && depth > 0) {
          const t = this.next();
          if (t.kind === "punct" && t.value === "[") depth++;
          else if (t.kind === "punct" && t.value === "]") {
            depth--;
            if (depth === 0) break;
          }
          inner.push(t);
        }
        const head = inner[0];
        if (head?.kind === "ident" && head.value === "derive") {
          for (let k = 1; k < inner.length; k++) {
            const tok = inner[k]!;
            if (tok.kind === "ident" && inner[k + 1]?.value !== "::") derives.push(tok.value);
          }
        } else if (head?.kind === "ident" && head.value === "serde") {
          if (inner[1]?.value === "(" && inner.at(-1)?.value === ")") {
            serdeMeta.push(inner.slice(2, -1));
          }
        } else if (head?.kind === "ident" && head.value === "cfg") {
          if (inner.some((t) => t.kind === "ident" && t.value === "test")) isCfgTest = true;
        }
        continue;
      }
      if (this.is("punct", "#") && this.peek(1)?.value === "!" && this.peek(2)?.value === "[") {
        this.next();
        this.next();
        this.skipBalanced("[", "]");
        continue;
      }
      break;
    }

    return { docs, derives, serdeMeta, isCfgTest };
  }

  parseVisibility(): boolean {
    if (!this.eat("ident", "pub")) return false;
    if (this.is("punct", "(")) this.skipBalanced("(", ")");
    return true;
  }

  parseTypeParams(): string[] {
    if (!this.is("punct", "<")) return [];
    this.next();
    const params: string[] = [];
    let depth = 1;
    let expectParam = true;
    while (!this.eof() && depth > 0) {
      const t = this.next();
      if (t.kind === "punct" && t.value === "<") depth++;
      else if (t.kind === "punct" && t.value === ">") {
        depth--;
        if (depth === 0) break;
      } else if (depth === 1 && t.kind === "punct" && t.value === ",") {
        expectParam = true;
      } else if (depth === 1 && expectParam) {
        if (t.kind === "ident" && t.value !== "const") params.push(t.value);
        expectParam = false;
      }
    }
    return params;
  }

  skipWhereClause() {
    if (!this.eat("ident", "where")) return;
    while (!this.eof() && !this.is("punct", "{") && !this.is("punct", ";")) {
      if (this.is("punct", "(")) this.skipBalanced("(", ")");
      else if (this.is("punct", "[")) this.skipBalanced("[", "]");
      else if (this.is("punct", "<")) this.skipBalanced("<", ">");
      else this.next();
    }
  }

  parseType(): RustType {
    this.skipDocs();
    if (this.eat("punct", "&")) {
      if (this.is("lifetime")) this.next();
      this.eat("ident", "mut");
      return this.parseType();
    }
    if (this.eat("punct", "*")) {
      this.eat("ident", "const") || this.eat("ident", "mut");
      return this.parseType();
    }
    if (
      this.is("ident", "fn") ||
      (this.is("ident", "extern") && (this.peek(1)?.value === "fn" || this.peek(2)?.value === "fn")) ||
      (this.is("ident", "unsafe") && (this.peek(1)?.value === "fn" || this.peek(1)?.value === "extern"))
    ) {
      const startLine = this.peek()!.line;
      this.eat("ident", "unsafe");
      if (this.eat("ident", "extern") && this.is("string")) this.next();
      this.expect("ident", "fn");
      this.skipBalanced("(", ")");
      if (this.eat("punct", "->")) this.parseType();
      return { kind: "path", segments: ["fn"], args: [], line: startLine };
    }
    if (this.is("ident", "dyn") || this.is("ident", "impl")) {
      const kw = this.next();
      const inner = this.parseType();
      while (this.eat("punct", "+")) {
        if (this.is("lifetime")) this.next();
        else this.parseType();
      }
      return { kind: "path", segments: [kw.value], args: [inner], line: kw.line };
    }
    if (this.is("punct", "(")) {
      this.next();
      if (this.eat("punct", ")")) return { kind: "unit" };
      const items: RustType[] = [];
      while (!this.eof() && !this.is("punct", ")")) {
        items.push(this.parseType());
        if (!this.eat("punct", ",")) break;
      }
      this.expect("punct", ")");
      return items.length === 1 ? items[0]! : { kind: "tuple", items };
    }
    if (this.is("punct", "[")) {
      this.next();
      const elem = this.parseType();
      if (this.eat("punct", ";")) {
        const lenTok = this.expect("number");
        const len = Number.parseInt(lenTok.value.replaceAll("_", ""), 10);
        this.expect("punct", "]");
        return { kind: "array", elem, len };
      }
      this.expect("punct", "]");
      return { kind: "slice", elem };
    }

    const startLine = this.peek()?.line ?? 0;
    const segments: string[] = [];
    this.eat("punct", "::");
    segments.push(this.expect("ident").value);
    while (this.eat("punct", "::")) {
      if (this.is("punct", "<")) break;
      segments.push(this.expect("ident").value);
    }
    const args: RustType[] = [];
    if (this.eat("punct", "<")) {
      while (!this.eof() && !this.is("punct", ">")) {
        this.skipDocs();
        if (this.is("lifetime")) {
          this.next();
        } else if (this.is("ident") && this.peek(1)?.value === "=") {
          this.next();
          this.next();
          args.push(this.parseType());
        } else {
          args.push(this.parseType());
        }
        if (!this.eat("punct", ",")) break;
      }
      this.expect("punct", ">");
    }
    if (this.is("punct", "(")) {
      this.skipBalanced("(", ")");
      if (this.eat("punct", "->")) this.parseType();
    }
    return { kind: "path", segments, args, line: startLine };
  }

  parseUse(isPub: boolean, out: Map<string, UseBinding>) {
    this.expect("ident", "use");
    this.parseUseTree([], isPub, out);
    this.expect("punct", ";");
  }

  private parseUseTree(prefix: string[], isPub: boolean, out: Map<string, UseBinding>) {
    const segs = [...prefix];
    this.eat("punct", "::");
    while (true) {
      if (this.is("punct", "{")) {
        this.next();
        while (!this.eof() && !this.is("punct", "}")) {
          this.parseUseTree(segs, isPub, out);
          if (!this.eat("punct", ",")) break;
        }
        this.expect("punct", "}");
        return;
      }
      if (this.eat("punct", "*")) return;
      const seg = this.expect("ident").value;
      if (seg === "self" && segs.length > 0) {
        const alias = this.eat("ident", "as") ? this.expect("ident").value : segs.at(-1)!;
        if (alias !== "_") out.set(alias, { path: [...segs], isPub });
        return;
      }
      segs.push(seg);
      if (this.eat("punct", "::")) continue;
      const alias = this.eat("ident", "as") ? this.expect("ident").value : seg;
      if (alias !== "_") out.set(alias, { path: segs, isPub });
      return;
    }
  }

  parseStruct(modulePath: string[], docs: string[], derives: string[], serdeMeta: Token[][]): StructDef {
    const kw = this.expect("ident", "struct");
    const name = this.expect("ident").value;
    const typeParams = this.parseTypeParams();
    const serialize = derives.includes("Serialize");
    const deserialize = derives.includes("Deserialize");
    const serde = parseContainerSerde(serdeMeta);

    if (this.eat("punct", ";")) {
      return {
        kind: "struct",
        name,
        modulePath,
        file: this.file,
        line: kw.line,
        docs,
        typeParams,
        serialize,
        deserialize,
        serde,
        shape: "unit",
        fields: [],
        tupleFields: []
      };
    }

    if (this.is("punct", "(")) {
      this.next();
      const tupleFields: StructDef["tupleFields"] = [];
      while (!this.eof() && !this.is("punct", ")")) {
        const meta = this.parseOuterMeta();
        this.parseVisibility();
        const line = this.peek()?.line ?? kw.line;
        const type = this.parseType();
        tupleFields.push({ type, serde: parseFieldSerde(meta.serdeMeta), line });
        if (!this.eat("punct", ",")) break;
      }
      this.expect("punct", ")");
      this.skipWhereClause();
      this.expect("punct", ";");
      return {
        kind: "struct",
        name,
        modulePath,
        file: this.file,
        line: kw.line,
        docs,
        typeParams,
        serialize,
        deserialize,
        serde,
        shape: "tuple",
        fields: [],
        tupleFields
      };
    }

    this.skipWhereClause();
    const fields = this.parseNamedFields();
    return {
      kind: "struct",
      name,
      modulePath,
      file: this.file,
      line: kw.line,
      docs,
      typeParams,
      serialize,
      deserialize,
      serde,
      shape: "named",
      fields,
      tupleFields: []
    };
  }

  private parseNamedFields(): StructField[] {
    this.expect("punct", "{");
    const fields: StructField[] = [];
    while (!this.eof() && !this.is("punct", "}")) {
      const meta = this.parseOuterMeta();
      if (this.is("punct", "}")) break;
      this.parseVisibility();
      const nameTok = this.expect("ident");
      this.expect("punct", ":");
      const type = this.parseType();
      fields.push({
        name: nameTok.value,
        type,
        docs: meta.docs,
        serde: parseFieldSerde(meta.serdeMeta),
        line: nameTok.line
      });
      if (!this.eat("punct", ",")) break;
    }
    this.expect("punct", "}");
    return fields;
  }

  parseEnum(modulePath: string[], docs: string[], derives: string[], serdeMeta: Token[][]): EnumDef {
    const kw = this.expect("ident", "enum");
    const name = this.expect("ident").value;
    const typeParams = this.parseTypeParams();
    this.skipWhereClause();
    this.expect("punct", "{");

    const variants: EnumVariant[] = [];
    while (!this.eof() && !this.is("punct", "}")) {
      const meta = this.parseOuterMeta();
      if (this.is("punct", "}")) break;
      const nameTok = this.expect("ident");
      const vSerde = parseVariantSerde(meta.serdeMeta);
      let shape: EnumVariant["shape"] = "unit";
      let fields: StructField[] = [];
      const tupleFields: EnumVariant["tupleFields"] = [];

      if (this.is("punct", "{")) {
        shape = "named";
        fields = this.parseNamedFields();
      } else if (this.is("punct", "(")) {
        shape = "tuple";
        this.next();
        while (!this.eof() && !this.is("punct", ")")) {
          this.parseOuterMeta();
          const line = this.peek()?.line ?? nameTok.line;
          tupleFields.push({ type: this.parseType(), line });
          if (!this.eat("punct", ",")) break;
        }
        this.expect("punct", ")");
      }
      if (this.eat("punct", "=")) {
        while (!this.eof() && !this.is("punct", ",") && !this.is("punct", "}")) this.next();
      }
      variants.push({
        name: nameTok.value,
        docs: meta.docs,
        serde: vSerde,
        line: nameTok.line,
        shape,
        fields,
        tupleFields
      });
      if (!this.eat("punct", ",")) break;
    }
    this.expect("punct", "}");

    return {
      kind: "enum",
      name,
      modulePath,
      file: this.file,
      line: kw.line,
      docs,
      typeParams,
      serialize: derives.includes("Serialize"),
      deserialize: derives.includes("Deserialize"),
      serde: parseContainerSerde(serdeMeta),
      variants
    };
  }

  parseTypeAlias(modulePath: string[], docs: string[]): TypeAliasDef {
    const kw = this.expect("ident", "type");
    const name = this.expect("ident").value;
    const typeParams = this.parseTypeParams();
    this.skipWhereClause();
    this.expect("punct", "=");
    const target = this.parseType();
    this.expect("punct", ";");
    return {
      kind: "alias",
      name,
      modulePath,
      file: this.file,
      line: kw.line,
      docs,
      typeParams,
      target
    };
  }

  skipItem() {
    while (!this.eof()) {
      if (this.is("punct", ";")) {
        this.next();
        return;
      }
      if (this.is("punct", "{")) {
        this.skipBalanced("{", "}");
        return;
      }
      if (this.is("punct", "(")) {
        this.skipBalanced("(", ")");
        if (this.is("punct", ";")) {
          this.next();
          return;
        }
        continue;
      }
      if (this.is("punct", "[")) {
        this.skipBalanced("[", "]");
        continue;
      }
      this.next();
    }
  }
}

// --- Serde attribute parsing ---

function splitCommaTop(tokens: Token[]): Token[][] {
  const parts: Token[][] = [];
  let cur: Token[] = [];
  let depth = 0;
  for (const t of tokens) {
    if (t.kind === "punct" && (t.value === "(" || t.value === "[" || t.value === "{")) depth++;
    else if (t.kind === "punct" && (t.value === ")" || t.value === "]" || t.value === "}")) depth--;
    if (depth === 0 && t.kind === "punct" && t.value === ",") {
      if (cur.length) parts.push(cur);
      cur = [];
    } else {
      cur.push(t);
    }
  }
  if (cur.length) parts.push(cur);
  return parts;
}

const VALID_RENAME_RULES = new Set<SerdeRenameRule>([
  "lowercase",
  "UPPERCASE",
  "PascalCase",
  "camelCase",
  "snake_case",
  "SCREAMING_SNAKE_CASE",
  "kebab-case",
  "SCREAMING-KEBAB-CASE"
]);

function parseRenameRule(tok: Token | undefined): SerdeRenameRule | undefined {
  if (tok?.kind === "string" && VALID_RENAME_RULES.has(tok.value as SerdeRenameRule)) {
    return tok.value as SerdeRenameRule;
  }
  return undefined;
}

function parseContainerSerde(metaLists: Token[][]): SerdeContainerAttrs {
  const attrs: SerdeContainerAttrs = { unknown: [] };
  for (const list of metaLists) {
    for (const part of splitCommaTop(list)) {
      const key = part[0];
      if (!key || key.kind !== "ident") continue;
      const val = part[1]?.value === "=" ? part[2] : undefined;
      switch (key.value) {
        case "rename_all": {
          const rule = parseRenameRule(val);
          if (rule) attrs.renameAll = rule;
          else attrs.unknown.push({ name: `rename_all=${val?.value ?? "?"}`, line: key.line });
          break;
        }
        case "rename_all_fields": {
          const rule = parseRenameRule(val);
          if (rule) attrs.renameAllFields = rule;
          else attrs.unknown.push({ name: `rename_all_fields=${val?.value ?? "?"}`, line: key.line });
          break;
        }
        case "rename":
          if (val?.kind === "string") attrs.rename = val.value;
          break;
        case "tag":
          if (val?.kind === "string") attrs.tag = val.value;
          break;
        case "content":
          if (val?.kind === "string") attrs.content = val.value;
          break;
        case "untagged":
          attrs.untagged = true;
          break;
        case "transparent":
          attrs.transparent = true;
          break;
        case "default":
        case "deny_unknown_fields":
          break;
        default:
          attrs.unknown.push({ name: key.value, line: key.line });
      }
    }
  }
  return attrs;
}

function parseFieldSerde(metaLists: Token[][]): SerdeFieldAttrs {
  const attrs: SerdeFieldAttrs = { unknown: [] };
  for (const list of metaLists) {
    for (const part of splitCommaTop(list)) {
      const key = part[0];
      if (!key || key.kind !== "ident") continue;
      const val = part[1]?.value === "=" ? part[2] : undefined;
      switch (key.value) {
        case "rename":
          if (val?.kind === "string") attrs.rename = val.value;
          break;
        case "flatten":
          attrs.flatten = true;
          break;
        case "skip":
          attrs.skip = true;
          break;
        case "skip_serializing":
          attrs.skipSerializing = true;
          break;
        case "skip_deserializing":
          attrs.skipDeserializing = true;
          break;
        case "skip_serializing_if":
          if (val?.kind === "string") attrs.skipSerializingIf = val.value;
          break;
        case "default":
          attrs.hasDefault = true;
          break;
        default:
          attrs.unknown.push({ name: key.value, line: key.line });
      }
    }
  }
  return attrs;
}

function parseVariantSerde(metaLists: Token[][]): SerdeVariantAttrs {
  const attrs: SerdeVariantAttrs = { unknown: [] };
  for (const list of metaLists) {
    for (const part of splitCommaTop(list)) {
      const key = part[0];
      if (!key || key.kind !== "ident") continue;
      const val = part[1]?.value === "=" ? part[2] : undefined;
      switch (key.value) {
        case "rename":
          if (val?.kind === "string") attrs.rename = val.value;
          break;
        case "rename_all": {
          const rule = parseRenameRule(val);
          if (rule) attrs.renameAll = rule;
          else attrs.unknown.push({ name: `rename_all=${val?.value ?? "?"}`, line: key.line });
          break;
        }
        case "skip":
          attrs.skip = true;
          break;
        case "skip_serializing":
          attrs.skipSerializing = true;
          break;
        case "skip_deserializing":
          attrs.skipDeserializing = true;
          break;
        case "other":
          break;
        default:
          attrs.unknown.push({ name: key.value, line: key.line });
      }
    }
  }
  return attrs;
}
