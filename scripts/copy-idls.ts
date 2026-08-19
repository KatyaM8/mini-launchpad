import { cpSync, existsSync, mkdirSync } from "node:fs";
import { resolve } from "node:path";

const source = resolve("target", "idl");
const destination = resolve("frontend", "public", "idl");

mkdirSync(destination, { recursive: true });

for (const name of ["launchpad_oracle", "launchpad_minter"]) {
  const input = resolve(source, `${name}.json`);
  if (!existsSync(input)) {
    throw new Error(`IDL not found: ${input}`);
  }
  cpSync(input, resolve(destination, `${name}.json`));
}

console.log("IDL files copied to frontend/public/idl");
