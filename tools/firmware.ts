import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { ROOT, espEnv, run } from "./run";

const ROBOT = "apps/robot";
const OUT = `${ROBOT}/out`;
const ELF = `${ROBOT}/target/xtensa-esp32-espidf/release/rusure`;
const IMAGE = ["--chip", "esp32", "--flash-size", "4mb", "--partition-table", `${ROBOT}/partitions.csv`];

run(["cargo", "test", "--quiet", "-p", "plot"]);

const esp = espEnv();
run(["cargo", "build", "--release"], { cwd: join(ROOT, ROBOT), env: esp });
mkdirSync(join(ROOT, OUT), { recursive: true });
run(["espflash", "save-image", ...IMAGE, "--merge", "--skip-padding", ELF, `${OUT}/rusure.bin`], { env: esp });
run(["espflash", "save-image", ...IMAGE, ELF, `${OUT}/rusure-app.bin`], { env: esp });
