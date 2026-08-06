import { rmSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
rmSync(join(root, "npm", "dist"), { recursive: true, force: true });
rmSync(join(root, "npm", "src", "generated"), { recursive: true, force: true });
