// Liga os hooks deste repo no ~/.claude/settings.json sem mexer no resto. Pode rodar quantas vezes quiser.
// `node install.mjs --remover` desliga.
import fs from "node:fs";
import os from "node:os";
import path from "node:path";

const arquivo = path.join(os.homedir(), ".claude", "settings.json");
const script = path.join(import.meta.dirname, "skill-gate.mjs").replaceAll("\\", "/");
const cfg = fs.existsSync(arquivo) ? JSON.parse(fs.readFileSync(arquivo, "utf8")) : {};
const eventos = { PreToolUse: "Write|Edit", PostToolUse: "Skill|Read", UserPromptSubmit: "", UserPromptExpansion: "" };
const remover = process.argv.includes("--remover");

cfg.hooks ??= {};
for (const [evento, matcher] of Object.entries(eventos)) {
  const outros = (cfg.hooks[evento] ?? []).filter((g) => !JSON.stringify(g).includes("skill-gate.mjs"));
  const nosso = { ...(matcher && { matcher }), hooks: [{ type: "command", command: "node", args: [script], timeout: 10 }] };
  cfg.hooks[evento] = remover ? outros : [...outros, nosso];
  if (!cfg.hooks[evento].length) delete cfg.hooks[evento];
}
if (!Object.keys(cfg.hooks).length) delete cfg.hooks;
fs.writeFileSync(arquivo, `${JSON.stringify(cfg, null, 2)}\n`);
console.log(remover ? "hooks desligados em" : "hooks ligados em", arquivo);
