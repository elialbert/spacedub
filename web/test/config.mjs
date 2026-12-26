// The machine's configuration as text, as bridge.js makes it for the
// controller (see parse_config in crates/spacedub-wasm/src/lib.rs), here
// from the repository's own files.
import fs from 'node:fs';
import path from 'node:path';

export function repoConfig(root, { sr = 48000, tz = -21600, preset = 'e1', seed = 1 } = {}) {
  let cfg = `sr\t${sr}\ntz\t${tz}\nseed\t${seed}\npreset_name\t${preset}\n`;
  cfg += '@desk_yaml\n' + fs.readFileSync(path.join(root, 'config/desk.yaml'), 'utf8') + '\n';
  for (const f of fs.readdirSync(path.join(root, 'config/presets')).sort()) {
    if (f.endsWith('.yaml')) cfg += `@preset\t${f.slice(0, -5)}\t0\n` + fs.readFileSync(path.join(root, 'config/presets', f), 'utf8') + '\n';
  }
  return cfg;
}
