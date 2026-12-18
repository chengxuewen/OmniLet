// View-side runtime channel helper (Task 4.4): setData producer + immutable
// applyFrame consumer. Compiled as a classic script so the Android WebView can
// inject dist/omnilet-runtime.js and use globalThis.OmniletRuntime.

interface OmniPatch {
  schemaVersion: number;
  ops: OmniPatchOp[];
}

type OmniPatchOp =
  | { set: { path: string; value: unknown } }
  | { delete: { path: string } };

interface OmniDownFrame {
  seq: number;
  patch: OmniPatch;
}

const PATCH_SCHEMA_VERSION = 1;

function parseTokens(path: unknown): string[] {
  if (typeof path !== 'string') {
    throw new Error('invalid JSON pointer path: not a string');
  }
  if (path.includes('\0')) {
    throw new Error('invalid JSON pointer path: NUL not allowed');
  }
  if (path === '') {
    return [];
  }
  if (!path.startsWith('/')) {
    throw new Error("invalid JSON pointer path: must be empty or start with '/'");
  }
  return path.slice(1).split('/').map((raw) => {
    let token = '';
    for (let i = 0; i < raw.length; i += 1) {
      const ch = raw[i];
      if (ch === '~') {
        const next = raw[i + 1];
        if (next === '0') {
          token += '~';
          i += 1;
        } else if (next === '1') {
          token += '/';
          i += 1;
        } else {
          throw new Error('invalid JSON pointer path: bad RFC 6901 escape');
        }
      } else {
        token += ch;
      }
    }
    return token;
  });
}

function parseIndex(token: string, path: string): number {
  if (!/^(0|[1-9][0-9]*)$/.test(token)) {
    throw new Error('invalid array index in path ' + path);
  }
  const index = Number(token);
  if (!Number.isSafeInteger(index)) {
    throw new Error('invalid array index in path ' + path);
  }
  return index;
}

function cloneValue<T>(value: T): T {
  if (value === null || typeof value !== 'object') {
    return value;
  }
  if (Array.isArray(value)) {
    return value.map((item) => cloneValue(item)) as unknown as T;
  }
  const out: Record<string, unknown> = {};
  for (const key of Object.keys(value as Record<string, unknown>)) {
    out[key] = cloneValue((value as Record<string, unknown>)[key]);
  }
  return out as T;
}

function parentOf(root: unknown, tokens: string[], path: string): any {
  let node: any = root;
  for (let i = 0; i < tokens.length - 1; i += 1) {
    const token = tokens[i];
    if (Array.isArray(node)) {
      const index = parseIndex(token, path);
      if (index >= node.length) {
        throw new Error('index out of bounds in path ' + path);
      }
      node = node[index];
    } else if (node !== null && typeof node === 'object') {
      if (!Object.prototype.hasOwnProperty.call(node, token)) {
        throw new Error('parent not found in path ' + path);
      }
      node = node[token];
    } else {
      throw new Error('parent is not a container in path ' + path);
    }
  }
  return node;
}

function setAt(root: unknown, path: string, value: unknown): unknown {
  const tokens = parseTokens(path);
  if (tokens.length === 0) {
    return cloneValue(value);
  }
  const parent = parentOf(root, tokens, path);
  const last = tokens[tokens.length - 1];
  if (Array.isArray(parent)) {
    const index = parseIndex(last, path);
    if (index >= parent.length) {
      throw new Error('index out of bounds in path ' + path);
    }
    parent[index] = cloneValue(value);
    return root;
  }
  if (parent !== null && typeof parent === 'object') {
    parent[last] = cloneValue(value);
    return root;
  }
  throw new Error('parent is not a container in path ' + path);
}

function deleteAt(root: unknown, path: string): unknown {
  const tokens = parseTokens(path);
  if (tokens.length === 0) {
    throw new Error('cannot delete document root');
  }
  const parent = parentOf(root, tokens, path);
  const last = tokens[tokens.length - 1];
  if (Array.isArray(parent)) {
    const index = parseIndex(last, path);
    if (index >= parent.length) {
      throw new Error('index out of bounds in path ' + path);
    }
    parent.splice(index, 1);
    return root;
  }
  if (parent !== null && typeof parent === 'object') {
    if (!Object.prototype.hasOwnProperty.call(parent, last)) {
      throw new Error('key not found in path ' + path);
    }
    delete parent[last];
    return root;
  }
  throw new Error('parent is not a container in path ' + path);
}

function setData(path: string, value: unknown, seq?: number): OmniDownFrame {
  parseTokens(path);
  return {
    seq: typeof seq === 'number' ? seq : 0,
    patch: {
      schemaVersion: PATCH_SCHEMA_VERSION,
      ops: [{ set: { path, value: cloneValue(value) } }],
    },
  };
}

function applyFrame<T>(state: T, frame: OmniDownFrame): T {
  if (frame === null || typeof frame !== 'object') {
    throw new Error('invalid frame');
  }
  const patch = frame.patch;
  if (patch === null || typeof patch !== 'object') {
    throw new Error('invalid patch');
  }
  if (patch.schemaVersion !== PATCH_SCHEMA_VERSION) {
    throw new Error('unsupported patch schemaVersion ' + String(patch.schemaVersion));
  }
  if (!Array.isArray(patch.ops)) {
    throw new Error('invalid patch ops');
  }
  let result: unknown = cloneValue(state);
  for (const op of patch.ops) {
    if (op !== null && typeof op === 'object' && 'set' in op) {
      const setOp = (op as { set: { path: unknown; value: unknown } }).set;
      if (setOp === null || typeof setOp !== 'object') {
        throw new Error('invalid set op');
      }
      result = setAt(result, setOp.path as string, setOp.value);
    } else if (op !== null && typeof op === 'object' && 'delete' in op) {
      const delOp = (op as { delete: { path: unknown } }).delete;
      if (delOp === null || typeof delOp !== 'object') {
        throw new Error('invalid delete op');
      }
      result = deleteAt(result, delOp.path as string);
    } else {
      throw new Error('invalid patch op');
    }
  }
  return result as T;
}

(globalThis as Record<string, unknown>).OmniletRuntime = { setData, applyFrame };
