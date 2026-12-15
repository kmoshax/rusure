import { existsSync, readFileSync } from "node:fs";
import { homedir } from "node:os";
import { join, resolve } from "node:path";

export const ROOT = resolve(import.meta.dir, "..");

const TOOLCHAIN = process.env.RUSURE_TOOLCHAIN ?? join(homedir(), ".local/share/o3s-rust");

type Env = Record<string, string>;

export function rustEnv(): Env {
  const cargoHome = join(TOOLCHAIN, "cargo");
  return {
    ...(process.env as Env),
    RUSTUP_HOME: join(TOOLCHAIN, "rustup"),
    CARGO_HOME: cargoHome,
    PATH: `${join(cargoHome, "bin")}:${process.env.PATH}`,
  };
}

export function espEnv(): Env {
  const env = rustEnv();
  const exports = join(TOOLCHAIN, "export-esp.sh");
  if (!existsSync(exports)) throw new Error(`ESP toolchain not found: ${exports}`);
  for (const [, name, value] of readFileSync(exports, "utf8").matchAll(/^export (\w+)="(.*)"$/gm)) {
    env[name] = value.replaceAll(`$${name}`, env[name] ?? "");
  }
  // ESP-IDF 5.3 needs Python 3.12 and esp-clang needs libxml2.so.2; both ship inside the toolchain folder.
  env.PATH = `${join(TOOLCHAIN, "pyshim")}:${env.PATH}`;
  env.LD_LIBRARY_PATH = join(TOOLCHAIN, "lib");
  return env;
}

export function run(cmd: string[], options: { env?: Env; cwd?: string } = {}) {
  console.log(`$ ${cmd.join(" ")}`);
  const { exitCode } = Bun.spawnSync(cmd, {
    cwd: options.cwd ?? ROOT,
    env: options.env ?? rustEnv(),
    stdio: ["inherit", "inherit", "inherit"],
  });
  if (exitCode !== 0) process.exit(exitCode ?? 1);
}
