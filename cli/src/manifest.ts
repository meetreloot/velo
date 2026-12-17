// Manifest validation mirroring the rules enforced by the Velo app (src/manifest.rs).
export const DESKTOP_KEYS = [
  "hide", "left", "tasks", "seconds", "badges", "monitors", "animations", "search", "labels",
  "files", "hidden", "computer", "compact", "checks", "thumbs", "separate", "status",
  "recent", "frequent", "icons", "shadow", "selection", "dark", "apps", "glass", "accent",
];

export const identifier = (s: unknown): s is string =>
  typeof s === "string" && /^[A-Za-z0-9_-]{1,64}$/.test(s);

const isI32 = (n: unknown): n is number =>
  typeof n === "number" && Number.isInteger(n) && n >= -2147483648 && n <= 2147483647;

function accepts(setting: any, value: any): boolean {
  switch (setting.type) {
    case "slider":
      return isI32(setting.min) && isI32(setting.max) && setting.min < setting.max &&
        isI32(value) && value >= setting.min && value <= setting.max;
    case "select":
      return Array.isArray(setting.options) && setting.options.length <= 64 &&
        setting.options.every((o: unknown) => typeof o === "string") &&
        typeof value === "string" && value.length <= 4096 && setting.options.includes(value);
    case "color":
      return typeof value === "string" && /^#[0-9a-fA-F]{6}$/.test(value);
    case "boolean":
      return typeof value === "boolean";
    case "integer":
    case "int":
      return isI32(value);
    case "string":
      return typeof value === "string" && value.length <= 4096;
    default:
      return false;
  }
}

export function validateManifest(m: any): void {
  const fail = (msg: string): never => {
    throw new Error(`manifest.json: ${msg}`);
  };
  if (!m || typeof m !== "object") fail("expected an object");
  if (!identifier(m.id)) fail("id must be 1-64 characters A-Z a-z 0-9 _ -");
  if (typeof m.name !== "string" || !m.name.trim() || m.name.length > 256) fail("name must be 1-256 characters");
  if (typeof m.version !== "string" || !m.version.trim() || m.version.length > 64) fail("version must be 1-64 characters");
  if (m.desktop !== undefined) {
    if (typeof m.desktop !== "object" || m.desktop === null || Array.isArray(m.desktop)) fail("desktop must be an object");
    for (const [key, value] of Object.entries(m.desktop)) {
      if (!DESKTOP_KEYS.includes(key)) fail(`unknown desktop key "${key}"`);
      if (typeof value !== "boolean") fail(`desktop.${key} must be a boolean`);
    }
  }
  if (m.minBuild !== undefined && (!Number.isInteger(m.minBuild) || m.minBuild < 0)) fail("minBuild must be a non-negative integer");
  const settings = m.settings ?? [];
  if (!Array.isArray(settings) || settings.length > 64) fail("settings must be an array of at most 64 entries");
  const keys = new Set<string>();
  for (const s of settings) {
    if (!identifier(s?.key)) fail("each setting needs a valid key");
    if (keys.has(s.key)) fail(`duplicate setting key "${s.key}"`);
    keys.add(s.key);
    if (!accepts(s, s.default)) fail(`setting "${s.key}" has an invalid type or default`);
  }
}