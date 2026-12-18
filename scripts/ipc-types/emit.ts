// TypeScript wire-format emitter for parsed Rust IPC items, following Serde's
// JSON representation rules (rename_all, tag/content/untagged, flatten, skip,
// skip_serializing_if, tuples, fixed arrays, maps, and type aliases).
import type {
  EnumDef,
  ParsedModule,
  RustItem,
  RustType,
  SerdeFieldAttrs,
  SerdeRenameRule,
  SerdeVariantAttrs,
  StructDef,
  StructField
} from "./rust-parser";

export const PRIMITIVE_NUMBER = new Set([
  "i8",
  "i16",
  "i32",
  "i64",
  "i128",
  "isize",
  "u8",
  "u16",
  "u32",
  "u64",
  "u128",
  "usize",
  "f32",
  "f64"
]);

export const PRIMITIVE_STRING = new Set(["String", "str", "char"]);

export type ResolveFn = (fromMod: ParsedModule, segments: string[]) => RustItem | null;

export function itemKey(item: RustItem): string {
  return `${item.modulePath.join("::")}::${item.name}`;
}

export function isSkippedField(serde: SerdeFieldAttrs, owner: StructDef | EnumDef): boolean {
  if (serde.skip) return true;
  if (serde.skipSerializing && !owner.deserialize) return true;
  if (serde.skipDeserializing && !owner.serialize) return true;
  return false;
}

export function isSkippedVariant(serde: SerdeVariantAttrs, owner: EnumDef): boolean {
  if (serde.skip) return true;
  if (serde.skipSerializing && !owner.deserialize) return true;
  if (serde.skipDeserializing && !owner.serialize) return true;
  return false;
}

function splitWords(name: string): string[] {
  if (name.includes("_")) {
    return name.split("_").filter(Boolean);
  }
  return name
    .replace(/([a-z0-9])([A-Z])/g, "$1_$2")
    .replace(/([A-Z]+)([A-Z][a-z])/g, "$1_$2")
    .split("_")
    .filter(Boolean);
}

function applyRenameRule(name: string, rule: SerdeRenameRule | undefined): string {
  if (!rule) return name;
  const words = splitWords(name);
  switch (rule) {
    case "lowercase":
      return name.toLowerCase();
    case "UPPERCASE":
      return name.toUpperCase();
    case "PascalCase":
      return words.map((w) => w[0]!.toUpperCase() + w.slice(1).toLowerCase()).join("");
    case "camelCase":
      return words.map((w, i) => (i === 0 ? w.toLowerCase() : w[0]!.toUpperCase() + w.slice(1).toLowerCase())).join("");
    case "snake_case":
      return words.map((w) => w.toLowerCase()).join("_");
    case "SCREAMING_SNAKE_CASE":
      return words.map((w) => w.toUpperCase()).join("_");
    case "kebab-case":
      return words.map((w) => w.toLowerCase()).join("-");
    case "SCREAMING-KEBAB-CASE":
      return words.map((w) => w.toUpperCase()).join("-");
  }
}

function pascalCase(snake: string): string {
  return snake
    .split("_")
    .filter(Boolean)
    .map((part) => part[0]!.toUpperCase() + part.slice(1))
    .join("");
}

/** Deterministic TypeScript name for a Rust IPC item, prefixed by its module scope. */
export function tsNameOf(item: RustItem): string {
  const scope =
    item.modulePath[0] === "ipc"
      ? item.modulePath.length === 1
        ? "Ipc"
        : pascalCase(item.modulePath[1]!)
      : pascalCase(item.modulePath[0] ?? "App");
  if (item.name === scope || (item.name.startsWith(scope) && /[A-Z]/.test(item.name[scope.length] ?? ""))) {
    return item.name;
  }
  return `${scope}${item.name}`;
}

function isOptionType(type: RustType): RustType | null {
  if (type.kind === "path" && type.segments.at(-1) === "Option" && type.args.length === 1) {
    return type.args[0]!;
  }
  return null;
}

function formatDocComment(docs: string[], indent: string): string {
  if (docs.length === 0) return "";
  const joined = docs.join(" ").replace(/\*\//g, "*\\/");
  return `${indent}/** ${joined} */\n`;
}

function indentLines(text: string, by: string): string {
  return text
    .split("\n")
    .map((line, i) => (i === 0 || !line ? line : by + line))
    .join("\n");
}

function emitType(
  type: RustType,
  fromMod: ParsedModule,
  typeParams: Set<string>,
  resolve: ResolveFn,
  tsNames: Map<string, string>,
  needsParens = false
): string {
  switch (type.kind) {
    case "unit":
      return "null";
    case "tuple": {
      const inner = type.items.map((t) => emitType(t, fromMod, typeParams, resolve, tsNames)).join(", ");
      return `[${inner}]`;
    }
    case "array": {
      const elem = emitType(type.elem, fromMod, typeParams, resolve, tsNames);
      return `[${Array.from({ length: type.len }, () => elem).join(", ")}]`;
    }
    case "slice": {
      const elem = emitType(type.elem, fromMod, typeParams, resolve, tsNames, true);
      return `${elem}[]`;
    }
    case "path": {
      const last = type.segments.at(-1)!;
      if (type.segments.length === 1) {
        if (typeParams.has(last)) return last;
        if (last === "bool") return "boolean";
        if (PRIMITIVE_NUMBER.has(last)) return "number";
        if (PRIMITIVE_STRING.has(last)) return "string";
      }
      if (last === "Cow" && type.args.length === 1) {
        return emitType(type.args[0]!, fromMod, typeParams, resolve, tsNames, needsParens);
      }
      if ((last === "Box" || last === "Rc" || last === "Arc") && type.args.length === 1) {
        return emitType(type.args[0]!, fromMod, typeParams, resolve, tsNames, needsParens);
      }
      if (last === "Option" && type.args.length === 1) {
        const inner = emitType(type.args[0]!, fromMod, typeParams, resolve, tsNames);
        const result = `${inner} | null`;
        return needsParens ? `(${result})` : result;
      }
      if ((last === "Vec" || last === "HashSet" || last === "BTreeSet") && type.args.length === 1) {
        const elem = emitType(type.args[0]!, fromMod, typeParams, resolve, tsNames, true);
        return `${elem}[]`;
      }
      if ((last === "HashMap" || last === "BTreeMap") && type.args.length === 2) {
        const k = emitType(type.args[0]!, fromMod, typeParams, resolve, tsNames);
        const v = emitType(type.args[1]!, fromMod, typeParams, resolve, tsNames);
        return `Record<${k}, ${v}>`;
      }
      if (
        (type.segments.length === 2 && type.segments[0] === "serde_json" && last === "Value") ||
        (type.segments.length === 1 && last === "Value")
      ) {
        return "unknown";
      }

      const resolved = resolve(fromMod, type.segments);
      if (!resolved) {
        throw new Error(`${fromMod.file}:${type.line}: cannot resolve IPC type \`${type.segments.join("::")}\``);
      }
      const name = tsNames.get(itemKey(resolved));
      if (!name) {
        throw new Error(
          `${fromMod.file}:${type.line}: IPC type \`${resolved.name}\` (${resolved.file}:${resolved.line}) is missing Serialize/Deserialize`
        );
      }
      if (type.args.length > 0) {
        const args = type.args.map((a) => emitType(a, fromMod, typeParams, resolve, tsNames)).join(", ");
        return `${name}<${args}>`;
      }
      return name;
    }
  }
}

function emitStructFields(
  fields: StructField[],
  renameAll: SerdeRenameRule | undefined,
  owner: StructDef | EnumDef,
  fromMod: ParsedModule,
  typeParams: Set<string>,
  resolve: ResolveFn,
  tsNames: Map<string, string>,
  extraLeading: string[] = []
): { props: string[]; flattened: string[] } {
  const props: string[] = [...extraLeading];
  const flattened: string[] = [];

  for (const field of fields) {
    if (field.serde.unknown.length) {
      const bad = field.serde.unknown[0]!;
      throw new Error(`${fromMod.file}:${bad.line}: unsupported #[serde(${bad.name})] on field \`${field.name}\``);
    }
    if (isSkippedField(field.serde, owner)) continue;
    if (field.serde.flatten) {
      flattened.push(emitType(field.type, fromMod, typeParams, resolve, tsNames, true));
      continue;
    }
    const wireName = field.serde.rename ?? applyRenameRule(field.name, renameAll);
    const propKey = /^[a-zA-Z_$][a-zA-Z0-9_$]*$/.test(wireName) ? wireName : JSON.stringify(wireName);
    const optInner = isOptionType(field.type);
    const optional = Boolean(field.serde.skipSerializingIf);
    const tsType =
      optional && optInner && field.serde.skipSerializingIf === "Option::is_none"
        ? emitType(optInner, fromMod, typeParams, resolve, tsNames)
        : emitType(field.type, fromMod, typeParams, resolve, tsNames);
    const doc = formatDocComment(field.docs, "  ");
    props.push(`${doc}  ${propKey}${optional ? "?" : ""}: ${tsType};`);
  }

  return { props, flattened };
}

function combineObjectAndFlattened(props: string[], flattened: string[]): string {
  const parts: string[] = [];
  if (props.length > 0 || flattened.length === 0) {
    parts.push(props.length === 0 ? "Record<string, never>" : `{\n${props.join("\n")}\n}`);
  }
  for (const flat of flattened) parts.push(flat);
  return parts.join(" & ");
}

export function emitItem(
  item: RustItem,
  fromMod: ParsedModule,
  resolve: ResolveFn,
  tsNames: Map<string, string>
): string {
  const tsName = tsNames.get(itemKey(item))!;
  const typeParams = new Set(item.typeParams);
  const genericSig = item.typeParams.length > 0 ? `<${item.typeParams.join(", ")}>` : "";
  const doc = formatDocComment(item.docs, "");

  if (item.kind === "alias") {
    const body = emitType(item.target, fromMod, typeParams, resolve, tsNames);
    return `${doc}export type ${tsName}${genericSig} = ${body};`;
  }

  if (item.serde.unknown.length) {
    const bad = item.serde.unknown[0]!;
    throw new Error(`${item.file}:${bad.line}: unsupported #[serde(${bad.name})] on \`${item.name}\``);
  }

  if (item.kind === "struct") {
    if (item.shape === "unit") {
      return `${doc}export type ${tsName}${genericSig} = null;`;
    }
    if (item.shape === "tuple") {
      const kept = item.tupleFields.filter((f) => !isSkippedField(f.serde, item));
      if (kept.length === 1) {
        const inner = emitType(kept[0]!.type, fromMod, typeParams, resolve, tsNames);
        return `${doc}export type ${tsName}${genericSig} = ${inner};`;
      }
      const tuple = kept.map((f) => emitType(f.type, fromMod, typeParams, resolve, tsNames)).join(", ");
      return `${doc}export type ${tsName}${genericSig} = [${tuple}];`;
    }
    const { props, flattened } = emitStructFields(
      item.fields,
      item.serde.renameAll,
      item,
      fromMod,
      typeParams,
      resolve,
      tsNames
    );
    const body = combineObjectAndFlattened(props, flattened);
    return `${doc}export type ${tsName}${genericSig} = ${body};`;
  }

  const variants = item.variants.filter((v) => {
    if (v.serde.unknown.length) {
      const bad = v.serde.unknown[0]!;
      throw new Error(`${item.file}:${bad.line}: unsupported #[serde(${bad.name})] on variant \`${v.name}\``);
    }
    return !isSkippedVariant(v.serde, item);
  });

  if (variants.length === 0) {
    return `${doc}export type ${tsName}${genericSig} = never;`;
  }

  const members: string[] = [];
  for (const v of variants) {
    const tagVal = v.serde.rename ?? applyRenameRule(v.name, item.serde.renameAll);
    const fieldRename = v.serde.renameAll ?? item.serde.renameAllFields;

    if (item.serde.untagged) {
      if (v.shape === "unit") {
        members.push("null");
      } else if (v.shape === "tuple") {
        if (v.tupleFields.length === 1) {
          members.push(emitType(v.tupleFields[0]!.type, fromMod, typeParams, resolve, tsNames));
        } else {
          const tuple = v.tupleFields.map((f) => emitType(f.type, fromMod, typeParams, resolve, tsNames)).join(", ");
          members.push(`[${tuple}]`);
        }
      } else {
        const { props, flattened } = emitStructFields(
          v.fields,
          fieldRename,
          item,
          fromMod,
          typeParams,
          resolve,
          tsNames
        );
        members.push(combineObjectAndFlattened(props, flattened));
      }
      continue;
    }

    if (item.serde.tag && item.serde.content) {
      const tagProp = `  ${item.serde.tag}: ${JSON.stringify(tagVal)};`;
      if (v.shape === "unit") {
        members.push(`{ ${item.serde.tag}: ${JSON.stringify(tagVal)} }`);
      } else if (v.shape === "tuple") {
        const inner =
          v.tupleFields.length === 1
            ? emitType(v.tupleFields[0]!.type, fromMod, typeParams, resolve, tsNames)
            : `[${v.tupleFields.map((f) => emitType(f.type, fromMod, typeParams, resolve, tsNames)).join(", ")}]`;
        members.push(`{\n${tagProp}\n  ${item.serde.content}: ${inner};\n}`);
      } else {
        const { props, flattened } = emitStructFields(
          v.fields,
          fieldRename,
          item,
          fromMod,
          typeParams,
          resolve,
          tsNames
        );
        const contentType = combineObjectAndFlattened(props, flattened);
        members.push(`{\n${tagProp}\n  ${item.serde.content}: ${contentType};\n}`);
      }
      continue;
    }

    if (item.serde.tag) {
      const tagProp = `  ${item.serde.tag}: ${JSON.stringify(tagVal)};`;
      if (v.shape === "unit") {
        members.push(`{ ${item.serde.tag}: ${JSON.stringify(tagVal)} }`);
      } else if (v.shape === "tuple") {
        if (v.tupleFields.length !== 1) {
          throw new Error(
            `${item.file}:${v.line}: internally tagged tuple variant \`${item.name}::${v.name}\` is unsupported by serde`
          );
        }
        const inner = emitType(v.tupleFields[0]!.type, fromMod, typeParams, resolve, tsNames, true);
        members.push(`{ ${item.serde.tag}: ${JSON.stringify(tagVal)} } & ${inner}`);
      } else {
        const { props, flattened } = emitStructFields(
          v.fields,
          fieldRename,
          item,
          fromMod,
          typeParams,
          resolve,
          tsNames,
          [tagProp]
        );
        if (flattened.length === 0 && props.length === 1) {
          members.push(`{ ${item.serde.tag}: ${JSON.stringify(tagVal)} }`);
        } else {
          members.push(combineObjectAndFlattened(props, flattened));
        }
      }
      continue;
    }

    if (v.shape === "unit") {
      members.push(JSON.stringify(tagVal));
    } else if (v.shape === "tuple") {
      const propKey = /^[a-zA-Z_$][a-zA-Z0-9_$]*$/.test(tagVal) ? tagVal : JSON.stringify(tagVal);
      const inner =
        v.tupleFields.length === 1
          ? emitType(v.tupleFields[0]!.type, fromMod, typeParams, resolve, tsNames)
          : `[${v.tupleFields.map((f) => emitType(f.type, fromMod, typeParams, resolve, tsNames)).join(", ")}]`;
      members.push(`{ ${propKey}: ${inner} }`);
    } else {
      const propKey = /^[a-zA-Z_$][a-zA-Z0-9_$]*$/.test(tagVal) ? tagVal : JSON.stringify(tagVal);
      const { props, flattened } = emitStructFields(v.fields, fieldRename, item, fromMod, typeParams, resolve, tsNames);
      const inner = combineObjectAndFlattened(props, flattened);
      members.push(`{ ${propKey}: ${inner} }`);
    }
  }

  const allSingleLine = members.every((m) => !m.includes("\n"));
  if (allSingleLine && members.join(" | ").length <= 96) {
    return `${doc}export type ${tsName}${genericSig} = ${members.join(" | ")};`;
  }
  const formatted = members.map((m) => `  | ${indentLines(m, "    ")}`).join("\n");
  return `${doc}export type ${tsName}${genericSig} =\n${formatted};`;
}
