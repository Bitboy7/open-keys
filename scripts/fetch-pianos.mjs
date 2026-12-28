// Descarga los pianos muestreados de FreePats a src-tauri/sounds (no van en el repositorio).
import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const FREEPATS = "https://freepats.zenvoid.org/Piano";
const GITHUB = "https://github.com/freepats";
const PIANOS = {
  grand: [`${FREEPATS}/YDP-GrandPiano/YDP-GrandPiano-SF2-20160804.tar.bz2`, "d243dc3e182a60df2a16e92828c1821cf3eb5748b45e2e2bdcfa9cf7af056026"],
  upright: [`${FREEPATS}/UprightPianoKW/UprightPianoKW-small-SF2-20190703.7z`, "3bd025e7c2ffa9e6f3f99215ce383c9cebbac991cfbf9be1453cdb4328ec3492"],
  saloon: [`${GITHUB}/old-piano-FB/releases/download/2020-04-01/PianoFB-small-SF2-20200401.7z`, "e904474b1eb44088e3f508b65b9c387baa72cb58f7734f1495eab4c348cc89ce"],
  electric: [`${GITHUB}/fm-piano2/releases/download/2016-11-12/FM-Piano2-SF2-20161112.7z`, "2bec869d1b0e44a171ecd2016b4999b935f618eca5b5f74344e072e49f80a4e4"],
};

const out = fileURLToPath(new URL("../src-tauri/sounds/", import.meta.url));
mkdirSync(out, { recursive: true });

// En Windows el `tar` del sistema (libarchive) abre 7z; el de Git no.
const tar = process.platform === "win32" ? join(process.env.SystemRoot, "System32", "tar.exe") : "tar";
const find = (dir) => readdirSync(dir, { recursive: true }).find((f) => f.toLowerCase().endsWith(".sf2"));

for (const [name, [url, sha]] of Object.entries(PIANOS)) {
  const target = join(out, `${name}.sf2`);
  if (existsSync(target)) continue;
  console.log(`Descargando piano «${name}»…`);
  const response = await fetch(url);
  if (!response.ok) throw new Error(`${url}: ${response.status}`);
  const bytes = Buffer.from(await response.arrayBuffer());
  const got = createHash("sha256").update(bytes).digest("hex");
  if (got !== sha) throw new Error(`${name}: la suma SHA-256 no coincide (${got})`);
  const dir = mkdtempSync(join(tmpdir(), "openkeys-"));
  try {
    writeFileSync(join(dir, "piano.archive"), bytes);
    execFileSync(tar, ["-xf", "piano.archive"], { cwd: dir });
    copyFileSync(join(dir, find(dir)), target);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}
